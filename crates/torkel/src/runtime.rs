use crate::paths::DataDir;
use anyhow::{Context, Result, bail};
use libprotonup::{
    apps::AppInstallations,
    architecture::CpuArch,
    downloads::{self, Download, Release},
    files::{self, Decompressor},
    hashing::{self, HashSumType, HashSums},
    sources::{AssetFilter, CompatTool, Forge, ToolType},
};
use std::path::{Component, Path, PathBuf};
use tokio::{
    fs,
    io::{AsyncWriteExt, BufReader},
};

pub fn sources() -> Vec<CompatTool> {
    vec![CompatTool::new_custom(
        "whisky".into(),
        Forge::GitHub,
        "frankea".into(),
        "Whisky".into(),
        ToolType::WineBased,
        Some(AssetFilter::Prefix("Libraries".into())),
        None,
        Some("whisky-{version}".into()),
    )]
}

#[derive(serde::Serialize)]
pub struct Available {
    pub version: String,
    pub size: u64,
    pub verified: bool,
}

#[derive(serde::Serialize)]
pub struct Installed {
    pub name: String,
    pub path: PathBuf,
}

/// Writer that fails once more than `left` bytes arrive, so a wrong or hostile server
/// cannot fill the disk before the checksum is checked.
struct Capped<W> {
    inner: W,
    left: u64,
}

impl<W: tokio::io::AsyncWrite + Unpin> tokio::io::AsyncWrite for Capped<W> {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        if buf.len() as u64 > self.left {
            return std::task::Poll::Ready(Err(std::io::Error::other(
                "download is larger than announced",
            )));
        }
        let r = std::pin::Pin::new(&mut self.inner).poll_write(cx, buf);
        if let std::task::Poll::Ready(Ok(n)) = r {
            self.left -= n as u64;
        }
        r
    }
    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.inner).poll_flush(cx)
    }
    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::pin::Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

/// Download `url` into the new file `file`, refusing more than `max` bytes.
pub(crate) async fn download_capped(url: &str, file: &Path, max: u64) -> Result<()> {
    let mut out = Capped {
        inner: fs::File::create(file).await?,
        left: max,
    };
    downloads::download_to_async_write(url, &mut out).await?;
    out.flush().await?;
    Ok(())
}

fn download_info(release: &Release, tool: &CompatTool, runtimes: &Path) -> Download {
    let app = AppInstallations::Custom(runtimes.to_string_lossy().into_owned());
    release.get_download_info(&app, tool, CpuArch::X86)
}

pub async fn list_available(tool: &CompatTool) -> Result<Vec<Available>> {
    let releases = downloads::list_releases(tool).await?;
    Ok(releases
        .iter()
        .map(|r| download_info(r, tool, Path::new("")))
        .filter(|d| !d.download_url.is_empty())
        .map(|d| Available {
            version: d.version,
            size: d.size,
            verified: d.digest_sha256.is_some(),
        })
        .collect())
}

pub async fn list_installed(data: &DataDir) -> Result<Vec<Installed>> {
    let dir = data.guard(&data.runtimes())?;
    let mut rd = match fs::read_dir(&dir).await {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", dir.display())),
    };
    let mut out = Vec::new();
    while let Some(e) = rd.next_entry().await? {
        let name = e.file_name().to_string_lossy().into_owned();
        if !name.starts_with('.') && e.file_type().await?.is_dir() {
            out.push(Installed {
                name,
                path: e.path(),
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

/// A plain, visible folder name: one path component, not starting with a dot.
pub fn valid_name(name: &str) -> bool {
    single_component(name) && !name.starts_with('.')
}

fn single_component(name: &str) -> bool {
    let mut c = Path::new(name).components();
    matches!((c.next(), c.next()), (Some(Component::Normal(_)), None))
}

pub async fn install(
    data: &DataDir,
    tool: &CompatTool,
    version: &str,
    allow_unverified: bool,
) -> Result<Installed> {
    let runtimes = data.guard(&data.runtimes())?;
    let releases = downloads::list_releases(tool).await?;
    let release = releases
        .iter()
        .find(|r| r.tag_name == version)
        .with_context(|| format!("no runtime version {version:?} from {}", tool.name))?;
    let download = download_info(release, tool, &runtimes);
    if download.download_url.is_empty() {
        bail!("release {version} has no matching download");
    }
    if download.digest_sha256.is_none() && !allow_unverified {
        bail!("release {version} has no checksum; use --allow-unverified to install anyway");
    }
    let name = tool.installation_name(&download.version);
    if !single_component(&name) {
        bail!("invalid runtime name {name:?}");
    }
    let ext = ["tar.gz", "tar.xz", "tar.zst"]
        .into_iter()
        .find(|e| download.file_name.ends_with(e))
        .with_context(|| format!("unsupported archive {}", download.file_name))?;

    let cache = data.guard(&data.cache())?;
    fs::create_dir_all(&cache).await?;
    fs::create_dir_all(&runtimes).await?;
    // leftovers of an install that was killed half-way; safe because the caller holds the lock
    let mut rd = fs::read_dir(&runtimes).await?;
    while let Some(e) = rd.next_entry().await? {
        if e.file_name().to_string_lossy().starts_with(".staging-") {
            fs::remove_dir_all(e.path()).await?;
        }
    }
    let file = data.guard(&cache.join(format!("{name}.{ext}")))?;

    let result = fetch_and_unpack(tool, &download, &file, &runtimes).await;
    let _ = fs::remove_file(&file).await;
    result?;
    Ok(Installed {
        path: runtimes.join(&name),
        name,
    })
}

async fn fetch_and_unpack(
    tool: &CompatTool,
    download: &Download,
    file: &Path,
    runtimes: &Path,
) -> Result<()> {
    eprintln!("Downloading {} MB...", download.size / 1_000_000);
    download_capped(&download.download_url, file, download.size).await?;

    if let Some(hex) = &download.digest_sha256 {
        let sums = HashSums {
            sum_content: hex.clone(),
            sum_type: HashSumType::Sha256,
        };
        let mut f = fs::File::open(file).await?;
        if !hashing::hash_check_file(&download.file_name, &mut f, sums).await? {
            bail!("checksum mismatch for {}", download.file_name);
        }
    }
    let reader = Decompressor::from_reader(
        BufReader::new(fs::File::open(file).await?),
        &download.file_name,
    )?;
    files::unpack_file(tool, download, reader, runtimes).await
}

pub async fn remove(data: &DataDir, name: &str) -> Result<()> {
    if !valid_name(name) {
        bail!("invalid runtime name {name:?}");
    }
    let path = data.guard(&data.runtimes().join(name))?;
    // symlink_metadata: a symlink named like a runtime must not be followed
    let meta = fs::symlink_metadata(&path)
        .await
        .with_context(|| format!("runtime {name:?} is not installed"))?;
    if !meta.is_dir() {
        bail!("runtime {name:?} is not installed");
    }
    fs::remove_dir_all(&path).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sha2::{Digest, Sha256};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn fixture() -> (Vec<u8>, String) {
        let mut tarb = tar::Builder::new(Vec::new());
        let body = b"hello";
        let mut h = tar::Header::new_gnu();
        h.set_size(body.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        tarb.append_data(&mut h, "Libraries/file.txt", &body[..])
            .unwrap();
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut gz, &tarb.into_inner().unwrap()).unwrap();
        let bytes = gz.finish().unwrap();
        let digest = hex::encode(Sha256::digest(&bytes));
        (bytes, digest)
    }

    async fn setup(digest: Option<String>) -> (MockServer, CompatTool, tempfile::TempDir, DataDir) {
        let (bytes, _) = fixture();
        let server = MockServer::start().await;
        let mut asset = json!({
            "url": "u", "id": 1, "name": "Libraries.tar.gz", "size": bytes.len(),
            "updated_at": "2024-01-01T00:00:00Z",
            "browser_download_url": format!("{}/dl/Libraries.tar.gz", server.uri()),
        });
        if let Some(d) = digest {
            asset["digest"] = json!(format!("sha256:{d}"));
        }
        Mock::given(method("GET"))
            .and(path("/o/r/releases"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                json!([{"tag_name": "v1.0.0", "name": "v1.0.0", "assets": [asset]}]),
            ))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/dl/Libraries.tar.gz"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(bytes))
            .mount(&server)
            .await;
        let tool = CompatTool::new_custom(
            "whisky".into(),
            Forge::Custom(server.uri()),
            "o".into(),
            "r".into(),
            ToolType::WineBased,
            Some(AssetFilter::Prefix("Libraries".into())),
            None,
            Some("whisky-{version}".into()),
        );
        let t = tempfile::tempdir().unwrap();
        let d = DataDir::at(t.path().join("data")).unwrap();
        (server, tool, t, d)
    }

    fn entries(p: PathBuf) -> usize {
        std::fs::read_dir(p).map_or(0, |r| r.count())
    }

    #[tokio::test]
    async fn install_verified_runtime() {
        let (_s, tool, _t, d) = setup(Some(fixture().1)).await;
        let i = install(&d, &tool, "v1.0.0", false).await.unwrap();
        assert_eq!(i.name, "whisky-v1.0.0");
        assert!(d.runtimes().join("whisky-v1.0.0/file.txt").is_file());
        assert_eq!(entries(d.cache()), 0);
        assert_eq!(list_installed(&d).await.unwrap().len(), 1);
        let a = list_available(&tool).await.unwrap();
        assert!(a[0].verified && a[0].version == "v1.0.0");
    }

    #[tokio::test]
    async fn install_rejects_wrong_digest() {
        let (_s, tool, _t, d) = setup(Some("0".repeat(64))).await;
        assert!(install(&d, &tool, "v1.0.0", false).await.is_err());
        assert_eq!(entries(d.runtimes()), 0);
        assert_eq!(entries(d.cache()), 0);
    }

    #[tokio::test]
    async fn install_refuses_unverified_by_default() {
        let (_s, tool, _t, d) = setup(None).await;
        assert!(install(&d, &tool, "v1.0.0", false).await.is_err());
        assert_eq!(entries(d.runtimes()), 0);
        install(&d, &tool, "v1.0.0", true).await.unwrap();
        assert!(d.runtimes().join("whisky-v1.0.0").is_dir());
    }

    #[tokio::test]
    async fn install_clears_leftover_staging() {
        let (_s, tool, _t, d) = setup(Some(fixture().1)).await;
        let stale = d.runtimes().join(".staging-old");
        std::fs::create_dir_all(stale.join("x")).unwrap();
        install(&d, &tool, "v1.0.0", false).await.unwrap();
        assert!(!stale.exists());
    }

    #[tokio::test]
    async fn install_unknown_version_errors() {
        let (_s, tool, _t, d) = setup(Some(fixture().1)).await;
        assert!(install(&d, &tool, "v9.9.9", false).await.is_err());
    }

    #[tokio::test]
    async fn remove_deletes_only_named_runtime() {
        let (_t, d) = {
            let t = tempfile::tempdir().unwrap();
            let d = DataDir::at(t.path().join("data")).unwrap();
            (t, d)
        };
        for n in ["a", "b"] {
            std::fs::create_dir_all(d.runtimes().join(n)).unwrap();
        }
        remove(&d, "a").await.unwrap();
        assert!(!d.runtimes().join("a").exists());
        assert!(d.runtimes().join("b").exists());
        assert!(remove(&d, "a").await.is_err());
    }

    #[tokio::test]
    async fn remove_rejects_path_tricks() {
        let t = tempfile::tempdir().unwrap();
        let d = DataDir::at(t.path().join("data")).unwrap();
        std::fs::create_dir_all(d.runtimes().join("a")).unwrap();
        std::fs::create_dir_all(d.root().join("x")).unwrap();
        for n in ["../x", "a/b", ".", "..", "", "/etc"] {
            assert!(remove(&d, n).await.is_err(), "{n}");
        }
        assert!(d.root().join("x").exists() && d.runtimes().join("a").exists());
    }

    #[tokio::test]
    async fn list_installed_empty_when_missing() {
        let t = tempfile::tempdir().unwrap();
        let d = DataDir::at(t.path().join("data")).unwrap();
        assert!(list_installed(&d).await.unwrap().is_empty());
    }
}
