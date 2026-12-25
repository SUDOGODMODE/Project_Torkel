use std::fmt;
use std::future;
use std::path::{Component, Path, PathBuf};
use std::pin::Pin;
use std::task::Poll;

use anyhow::{Context, Error, Result, anyhow};
use async_compression::tokio::bufread::{GzipDecoder, XzDecoder, ZstdDecoder};
use futures_util::StreamExt;
use pin_project::pin_project;
use tokio::fs::File;
use tokio::io::{AsyncBufRead, AsyncRead, BufReader, ReadBuf};
use tokio::{fs, io, pin};
use tokio_stream::wrappers::ReadDirStream;
use tokio_tar::{ArchiveBuilder, EntryType};

use crate::downloads::Download;
use crate::sources::CompatTool;
use crate::utils;

#[pin_project(project = DecompressorProject)]
pub enum Decompressor<R: AsyncBufRead + Unpin> {
    Gzip(#[pin] GzipDecoder<R>),
    Xz(#[pin] XzDecoder<R>),
    Zstd(#[pin] ZstdDecoder<R>),
}

pub(crate) fn check_supported_extension(file_name: &str) -> Result<String> {
    if file_name.ends_with("tar.gz") || file_name.ends_with("tgz") {
        Ok("tar.gz".to_owned())
    } else if file_name.ends_with("tar.zst") || file_name.ends_with("tar.zstd") {
        Ok("tar.zst".to_owned())
    } else if file_name.ends_with("tar.xz") || file_name.ends_with("txz") {
        Ok("tar.xz".to_owned())
    } else {
        Err(anyhow!(
            "Downloaded file wasn't of the expected type. (tar.(gz/xz/zst))"
        ))
    }
}

impl Decompressor<BufReader<File>> {
    pub async fn from_path(path: &Path) -> Result<Self> {
        let path_str = path.as_os_str().to_string_lossy();

        let file = File::open(path).await.with_context(|| {
            format!(
                "[Decompressing] Failed to unpack into destination: {}",
                path.display()
            )
        })?;

        // TODO: implement this using the same validation function
        if path_str.ends_with("tar.gz") {
            Ok(Decompressor::Gzip(GzipDecoder::new(BufReader::new(file))))
        } else if path_str.ends_with("tar.xz") {
            Ok(Decompressor::Xz(XzDecoder::new(BufReader::new(file))))
        } else if path_str.ends_with("tar.zst") {
            Ok(Decompressor::Zstd(ZstdDecoder::new(BufReader::new(file))))
        } else {
            Err(Error::msg(format!(
                "no decompress\nPath: {}",
                path.display()
            )))
        }
    }
}

impl<R: AsyncBufRead + Unpin> Decompressor<R> {
    /// Creates a Decompressor from any AsyncBufRead reader.
    ///
    /// This allows wrapping the reader with progress trackers or other
    /// middleware before decompression.
    pub fn from_reader(reader: R, path_str: &str) -> Result<Self> {
        if path_str.ends_with("tar.gz") || path_str.ends_with(".tgz") {
            Ok(Decompressor::Gzip(GzipDecoder::new(reader)))
        } else if path_str.ends_with("tar.xz") || path_str.ends_with(".txz") {
            Ok(Decompressor::Xz(XzDecoder::new(reader)))
        } else if path_str.ends_with("tar.zst") || path_str.ends_with("tar.zstd") {
            Ok(Decompressor::Zstd(ZstdDecoder::new(reader)))
        } else {
            Err(Error::msg(format!("unsupported compression: {}", path_str)))
        }
    }
}

impl<R: AsyncBufRead + Unpin> AsyncRead for Decompressor<R> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match self.project() {
            DecompressorProject::Gzip(reader) => {
                pin!(reader);
                reader.poll_read(cx, buf)
            }
            DecompressorProject::Xz(reader) => {
                pin!(reader);
                reader.poll_read(cx, buf)
            }
            DecompressorProject::Zstd(reader) => {
                pin!(reader);
                reader.poll_read(cx, buf)
            }
        }
    }
}

/// Prepares downloaded file to be decompressed
///
/// Extracts into `<install_path>/.staging-<name>` and renames it to
/// `<install_path>/<name>` on success. Fails if the target already exists.
pub async fn unpack_file<R: AsyncRead + Unpin>(
    compat_tool: &CompatTool,
    download: &Download,
    reader: R,
    install_path: &Path,
) -> Result<()> {
    let install_dir = utils::expand_tilde(install_path)
        .with_context(|| format!("Cannot resolve install path: {}", install_path.display()))?;
    let name = compat_tool.installation_name(&download.version);

    let mut name_parts = Path::new(&name).components();
    if !matches!(
        (name_parts.next(), name_parts.next()),
        (Some(Component::Normal(_)), None)
    ) {
        return Err(anyhow!("Invalid installation name: {name:?}"));
    }

    let target = install_dir.join(&name);
    if fs::symlink_metadata(&target).await.is_ok() {
        return Err(anyhow!("{} already exists", target.display()));
    }

    let staging = install_dir.join(format!(".staging-{name}"));
    // a leftover staging folder can only come from an aborted install
    match fs::remove_dir_all(&staging).await {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(e).context("Cannot clear old staging folder");
        }
        _ => {}
    }
    fs::create_dir_all(&staging)
        .await
        .with_context(|| format!("Cannot create {}", staging.display()))?;

    let result = match decompress_with_new_top_level(reader, &staging).await {
        Ok(()) => fs::rename(&staging, &target)
            .await
            .with_context(|| format!("Cannot move {} into place", staging.display())),
        Err(e) => Err(e),
    };
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging).await;
    }
    result
}

/// Maps an archive path to a path inside `root`, dropping the archive's own
/// top-level folder. Only plain names are accepted.
fn map_entry_path(root: &Path, entry_path: &Path, is_dir: bool) -> Result<PathBuf> {
    let mut parts = Vec::new();
    for c in entry_path.components() {
        match c {
            Component::CurDir if parts.is_empty() => {}
            Component::Normal(p) => parts.push(p),
            _ => return Err(anyhow!("Unsafe path in archive: {}", entry_path.display())),
        }
    }
    let mut mapped = root.to_path_buf();
    match parts.as_slice() {
        [] if is_dir => {}
        [] => return Err(anyhow!("Empty path in archive")),
        [only] if !is_dir => mapped.push(only),
        [_] => {}
        [_, rest @ ..] => mapped.extend(rest),
    }
    Ok(mapped)
}

/// A symlink target must be relative and must not climb out of the tree
/// (checked lexically; `depth` is the folder depth of the link's parent).
fn check_symlink_target(target: &Path, mut depth: usize) -> Result<()> {
    let mut descended = false;
    for c in target.components() {
        match c {
            Component::Normal(_) => {
                depth += 1;
                descended = true;
            }
            Component::CurDir => {}
            // a name may itself be a symlink to `.`, so `..` after it cannot be counted lexically
            Component::ParentDir if descended => {
                return Err(anyhow!(
                    "Symlink climbs after descending: {}",
                    target.display()
                ));
            }
            Component::ParentDir => {
                depth = depth
                    .checked_sub(1)
                    .ok_or_else(|| anyhow!("Symlink leaves the archive: {}", target.display()))?;
            }
            _ => return Err(anyhow!("Absolute symlink in archive: {}", target.display())),
        }
    }
    Ok(())
}

/// Entries must not be written through a symlink created earlier in the same archive.
async fn ensure_no_symlink_ancestor(root: &Path, path: &Path) -> Result<()> {
    let mut cur = path.parent();
    while let Some(dir) = cur {
        if dir == root || !dir.starts_with(root) {
            break;
        }
        if let Ok(m) = fs::symlink_metadata(dir).await
            && m.file_type().is_symlink()
        {
            return Err(anyhow!(
                "Archive writes through a symlink: {}",
                dir.display()
            ));
        }
        cur = dir.parent();
    }
    Ok(())
}

/// decompress_with_new_top_level unpacks the tarball into `root`,
/// dropping the archive's top level folder
async fn decompress_with_new_top_level<R: AsyncRead + Unpin>(reader: R, root: &Path) -> Result<()> {
    let mut archive = ArchiveBuilder::new(reader)
        .set_unpack_xattrs(false)
        .set_preserve_permissions(true)
        .set_preserve_mtime(true)
        .set_overwrite(true)
        .set_ignore_zeros(false)
        .build();

    let mut entries = archive.entries()?;

    while let Some(entry) = entries.next().await {
        let mut entry = entry?;
        let entry_path = entry.path()?.into_owned();
        let kind = entry.header().entry_type();

        if matches!(kind, EntryType::XGlobalHeader | EntryType::XHeader) {
            continue;
        }

        // the tar reader would treat such an entry as a folder and apply the archive's mode to it
        if !kind.is_dir() && entry_path.as_os_str().as_encoded_bytes().ends_with(b"/") {
            return Err(anyhow!(
                "File entry with folder name in archive: {}",
                entry_path.display()
            ));
        }

        let new_path = map_entry_path(root, &entry_path, kind.is_dir())?;
        if new_path != root {
            ensure_no_symlink_ancestor(root, &new_path).await?;
            if let Some(parent) = new_path.parent() {
                fs::create_dir_all(parent).await?;
            }
        }

        if kind.is_dir() {
            fs::create_dir_all(&new_path).await?;
        } else if kind.is_file() {
            entry.unpack(&new_path).await?;
        } else if kind.is_symlink() {
            let target = entry
                .link_name()?
                .ok_or_else(|| anyhow!("Symlink without target: {}", entry_path.display()))?
                .into_owned();
            let depth = new_path
                .parent()
                .and_then(|p| p.strip_prefix(root).ok())
                .map_or(0, |p| p.components().count());
            check_symlink_target(&target, depth)?;
            fs::symlink(&target, &new_path).await?;
        } else if kind.is_hard_link() {
            let target = entry
                .link_name()?
                .ok_or_else(|| anyhow!("Hardlink without target: {}", entry_path.display()))?
                .into_owned();
            let target = map_entry_path(root, &target, false)?;
            ensure_no_symlink_ancestor(root, &target).await?;
            fs::hard_link(&target, &new_path).await?;
        } else {
            return Err(anyhow!(
                "Unsupported entry type in archive: {}",
                entry_path.display()
            ));
        }
    }

    Ok(())
}

/// check_if_exists checks if a folder exists in a path
pub async fn check_if_exists(path: &PathBuf) -> bool {
    let f_path = utils::expand_tilde(path).unwrap();
    let p = f_path.as_path();
    fs::metadata(p).await.map(|m| m.is_dir()).unwrap_or(false)
}

/// list_folders_in_path returns a vector of strings of the folders in a path
pub async fn list_folders_in_path(path: &PathBuf) -> Result<Vec<String>, anyhow::Error> {
    let f_path = utils::expand_tilde(path).unwrap();
    let paths_real: Vec<String> = ReadDirStream::new(tokio::fs::read_dir(f_path).await?)
        .filter_map(|e| future::ready(e.ok()))
        .filter(|e| future::ready(e.path().is_dir()))
        .map(|e| e.path().file_name().unwrap().to_str().unwrap().to_string())
        .collect()
        .await;
    Ok(paths_real)
}

/// Removes a directory and all its contents
pub async fn remove_dir_all(path: &PathBuf) -> Result<()> {
    let f_path = utils::expand_tilde(path).unwrap();
    let p = f_path.as_path();
    tokio::fs::remove_dir_all(p)
        .await
        .with_context(|| format!("[Remove] Failed to remove directory: {}", p.display()))?;
    Ok(())
}

/// Folder structure is a helper to Display a combo of Path and subpath
pub struct Folder(pub (PathBuf, String));

impl fmt::Display for Folder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Access the tuple's second element (String) using self.0.1
        write!(f, "{}", self.0.1)
    }
}

/// Folders is just an alias of `Vec<Folder>` to implement Display
pub struct Folders(pub Vec<Folder>);

impl fmt::Display for Folders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, folder) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{folder}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::{apps::AppInstallations, sources};

    use super::*;
    use anyhow::Result;
    use std::fs;
    use tar;
    use tempfile::tempdir;

    #[test]
    fn test_check_supported_extension() {
        struct TestCase {
            name: &'static str,
            file_name: String,
            expected: Result<String>,
        }

        let test_cases = vec![
            TestCase {
                name: "tar.gz",
                file_name: "my_archive.tar.gz".to_string(),
                expected: Ok("tar.gz".to_string()),
            },
            TestCase {
                name: "tgz",
                file_name: "another_archive.tgz".to_string(),
                expected: Ok("tar.gz".to_string()),
            },
            TestCase {
                name: "tar.zst",
                file_name: "data.tar.zst".to_string(),
                expected: Ok("tar.zst".to_string()),
            },
            TestCase {
                name: "tar.zstd",
                file_name: "backup.tar.zstd".to_string(),
                expected: Ok("tar.zst".to_string()),
            },
            TestCase {
                name: "tar.xz",
                file_name: "image.tar.xz".to_string(),
                expected: Ok("tar.xz".to_string()),
            },
            TestCase {
                name: "txz",
                file_name: "report.txz".to_string(),
                expected: Ok("tar.xz".to_string()),
            },
            TestCase {
                name: "unsupported extension - zip",
                file_name: "document.zip".to_string(),
                expected: Err(anyhow::anyhow!(
                    "Downloaded file wasn't of the expected type. (tar.(gz/xz/zst))",
                )),
            },
            TestCase {
                name: "unsupported extension - tar",
                file_name: "plain.tar".to_string(),
                expected: Err(anyhow::anyhow!(
                    "Downloaded file wasn't of the expected type. (tar.(gz/xz/zst))",
                )),
            },
            TestCase {
                name: "unsupported extension - no extension",
                file_name: "config".to_string(),
                expected: Err(anyhow::anyhow!(
                    "Downloaded file wasn't of the expected type. (tar.(gz/xz/zst))",
                )),
            },
            TestCase {
                name: "filename with supported extension in the middle",
                file_name: "prefix.tar.gz.suffix".to_string(),
                expected: Err(anyhow::anyhow!(
                    "Downloaded file wasn't of the expected type. (tar.(gz/xz/zst))",
                )),
            },
            TestCase {
                name: "empty filename",
                file_name: "".to_string(),
                expected: Err(anyhow::anyhow!(
                    "Downloaded file wasn't of the expected type. (tar.(gz/xz/zst))",
                )),
            },
        ];

        for test_case in test_cases {
            let result = check_supported_extension(&test_case.file_name);
            match (result, test_case.expected) {
                (Ok(actual), Ok(expected)) => {
                    assert_eq!(actual, expected, "Test '{}' failed", test_case.name)
                }
                (Err(actual), Err(expected)) => {
                    assert_eq!(
                        actual.to_string(),
                        expected.to_string(),
                        "Test '{}' failed",
                        test_case.name
                    );
                }
                (Ok(_), Err(_)) => panic!(
                    "Test '{}' failed: Expected error, got success",
                    test_case.name
                ),
                (Err(_), Ok(_)) => panic!(
                    "Test '{}' failed: Expected success, got error",
                    test_case.name
                ),
            }
        }
    }

    #[tokio::test]
    async fn test_unpack_with_new_top_level() {
        let empty = "".to_owned();

        let s = CompatTool::new_custom(
            empty.clone(),
            sources::Forge::GitHub,
            empty.clone(),
            empty.clone(),
            sources::ToolType::WineBased,
            None,
            None,
            None,
        );

        let d = Download {
            file_name: "test".to_owned(),
            for_app: AppInstallations::Steam,
            version: "new_top_123".to_owned(),
            hash_sum: None,
            download_url: "test.tar".to_owned(),
            size: 1,
            digest_sha256: None,
        };

        // Create a temporary directory for the test
        let temp_dir = tempdir().unwrap();
        let tar_path = temp_dir.path().join("test.tar");
        let output_dir = temp_dir.path().join("./output");
        let new_top_level = d.version.clone();

        // Create sample directory structure to tar
        let original_top = temp_dir.path().join("original_top");
        fs::create_dir_all(&original_top).unwrap();
        fs::write(original_top.join("file1.txt"), "test content").unwrap();
        fs::create_dir_all(original_top.join("subdir")).unwrap();
        fs::write(original_top.join("subdir/file2.txt"), "more content").unwrap();

        // Create a tar file
        let tar_file = fs::File::create(&tar_path).unwrap();
        let mut builder = tar::Builder::new(tar_file);
        builder
            .append_dir_all("original_top", &original_top)
            .unwrap();
        builder.finish().unwrap();

        let file = File::open(tar_path).await.unwrap();

        unpack_file(&s, &d, file, output_dir.as_path())
            .await
            .expect("Unpacking failed");

        // Verify the new directory structure
        let new_root = output_dir.join(new_top_level);
        assert!(new_root.exists(), "New top level directory not created");

        let file1 = new_root.join("file1.txt");
        assert!(file1.is_file(), "File not found in new structure");
        assert_eq!(fs::read_to_string(file1).unwrap(), "test content");

        let file2 = new_root.join("subdir/file2.txt");
        assert!(file2.is_file(), "Nested file not found");
        assert_eq!(fs::read_to_string(file2).unwrap(), "more content");
    }

    fn tool_and_download(version: &str) -> (CompatTool, Download) {
        let e = String::new();
        let tool = CompatTool::new_custom(
            e.clone(),
            sources::Forge::GitHub,
            e.clone(),
            e,
            sources::ToolType::WineBased,
            None,
            None,
            None,
        );
        let d = Download {
            version: version.to_owned(),
            ..Download::default()
        };
        (tool, d)
    }

    /// Builds a tar with raw header names, because `tar` refuses `..` and absolute names.
    fn raw_tar(entries: &[(&str, tar::EntryType, Option<&str>, &[u8])]) -> Vec<u8> {
        let mut b = tar::Builder::new(Vec::new());
        for (path, kind, link, data) in entries {
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(*kind);
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            h.as_old_mut().name[..path.len()].copy_from_slice(path.as_bytes());
            if let Some(l) = link {
                h.as_old_mut().linkname[..l.len()].copy_from_slice(l.as_bytes());
            }
            h.set_cksum();
            b.append(&h, *data).unwrap();
        }
        b.into_inner().unwrap()
    }

    async fn unpack_bytes(tar: &[u8], out: &Path) -> Result<()> {
        let (t, d) = tool_and_download("v1");
        unpack_file(&t, &d, tar, out).await
    }

    fn assert_nothing_left(dir: &Path) {
        let left: Vec<_> = fs::read_dir(dir).unwrap().collect();
        assert!(left.is_empty(), "left behind: {left:?}");
    }

    #[tokio::test]
    async fn rejects_parent_dir_entry() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[("top/../../evil", tar::EntryType::Regular, None, b"x")]);
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert!(!tmp.path().join("evil").exists());
        assert_nothing_left(&out);
    }

    #[tokio::test]
    async fn rejects_absolute_symlink() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[("top/link", tar::EntryType::Symlink, Some("/etc"), b"")]);
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert_nothing_left(&out);
    }

    #[tokio::test]
    async fn rejects_escaping_relative_symlink() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[("top/link", tar::EntryType::Symlink, Some("../../x"), b"")]);
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert_nothing_left(&out);
    }

    #[tokio::test]
    async fn rejects_chained_symlink_escape() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        fs::write(tmp.path().join("secret"), "SECRET").unwrap();
        let dir = tar::EntryType::Directory;
        let link = tar::EntryType::Symlink;
        let tar = raw_tar(&[
            ("top/a/b/c/", dir, None, b""),
            ("top/s", link, Some("."), b""),
            ("top/a/s", link, Some("."), b""),
            ("top/a/b/s", link, Some("."), b""),
            ("top/a/b/c/s", link, Some("."), b""),
            (
                "top/a/b/c/esc",
                link,
                Some("s/../s/../s/../s/../../secret"),
                b"",
            ),
        ]);
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert_nothing_left(&out);
    }

    #[tokio::test]
    async fn rejects_file_entry_with_trailing_slash() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[("top/d/", tar::EntryType::Regular, None, b"")]);
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert_nothing_left(&out);
    }

    #[tokio::test]
    async fn accepts_archive_without_top_level() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[
            ("./", tar::EntryType::Directory, None, b""),
            ("./f", tar::EntryType::Regular, None, b"x"),
        ]);
        unpack_bytes(&tar, &out).await.expect("leading ./ is fine");
        assert_eq!(fs::read_to_string(out.join("v1/f")).unwrap(), "x");
    }

    #[tokio::test]
    async fn rejects_write_through_symlink() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[
            ("top/d/l", tar::EntryType::Symlink, Some("../"), b""),
            ("top/d/l/f", tar::EntryType::Regular, None, b"x"),
        ]);
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert_nothing_left(&out);
    }

    #[tokio::test]
    async fn accepts_inner_relative_symlink() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[
            ("top/lib/b", tar::EntryType::Regular, None, b"data"),
            ("top/lib/a", tar::EntryType::Symlink, Some("b"), b""),
        ]);
        unpack_bytes(&tar, &out)
            .await
            .expect("inner symlink is fine");
        let a = out.join("v1/lib/a");
        assert!(a.symlink_metadata().unwrap().file_type().is_symlink());
        assert_eq!(fs::read_to_string(a).unwrap(), "data");
    }

    #[tokio::test]
    async fn hardlink_is_remapped() {
        use std::os::unix::fs::MetadataExt;
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[
            ("top/a.txt", tar::EntryType::Regular, None, b"hi"),
            ("top/b.txt", tar::EntryType::Link, Some("top/a.txt"), b""),
        ]);
        unpack_bytes(&tar, &out).await.expect("hardlink unpack");
        let (a, b) = (out.join("v1/a.txt"), out.join("v1/b.txt"));
        assert_eq!(fs::read_to_string(&b).unwrap(), "hi");
        assert_eq!(a.metadata().unwrap().ino(), b.metadata().unwrap().ino());
    }

    #[tokio::test]
    async fn rejects_escaping_hardlink() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[("top/b", tar::EntryType::Link, Some("/etc/hosts"), b"")]);
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert_nothing_left(&out);
    }

    #[tokio::test]
    async fn failed_unpack_leaves_no_staging() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let tar = raw_tar(&[("top/big", tar::EntryType::Regular, None, &[1u8; 4096])]);
        assert!(unpack_bytes(&tar[..1000], &out).await.is_err());
        assert_nothing_left(&out);
    }

    #[tokio::test]
    async fn refuses_existing_target() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        fs::create_dir_all(out.join("v1")).unwrap();
        fs::write(out.join("v1/keep"), "k").unwrap();
        let tar = raw_tar(&[("top/f", tar::EntryType::Regular, None, b"x")]);
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert_eq!(fs::read_to_string(out.join("v1/keep")).unwrap(), "k");
        assert!(!out.join("v1/f").exists());

        // an empty target would be silently replaced by rename() without the explicit check
        let out = tmp.path().join("out2");
        fs::create_dir_all(out.join("v1")).unwrap();
        assert!(unpack_bytes(&tar, &out).await.is_err());
        assert!(!out.join("v1/f").exists());
    }

    #[tokio::test]
    async fn rejects_non_plain_name() {
        let tmp = tempdir().unwrap();
        let out = tmp.path().join("out");
        let (t, d) = tool_and_download("../x");
        let tar = raw_tar(&[("top/f", tar::EntryType::Regular, None, b"x")]);
        assert!(unpack_file(&t, &d, &tar[..], &out).await.is_err());
        assert!(!tmp.path().join("x").exists());
    }
}
