//! Windows Steam inside an environment. Torkel never handles credentials: the user signs in
//! in Steam's own window.
use crate::env::{self, Env};
use crate::paths::DataDir;
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::PathBuf;

/// Valve's official installer. Valve publishes no checksum for it; it is fetched over HTTPS only.
pub const INSTALLER_URL: &str =
    "https://cdn.fastly.steamstatic.com/client/installer/SteamSetup.exe";
/// The installer is about 2.4 MB; anything far beyond that is not the installer.
const INSTALLER_MAX_BYTES: u64 = 50_000_000;
const STEAM_EXE: &str = r"C:\Program Files (x86)\Steam\steam.exe";
/// Steam's window is a built-in browser that often stays blank under Wine with GPU rendering.
const START_ARGS: [&str; 2] = ["-cef-disable-gpu", "-cef-disable-gpu-compositing"];

fn steam_exe(data: &DataDir, env: &Env) -> Result<PathBuf> {
    data.guard(
        &env.prefix()
            .join("drive_c/Program Files (x86)/Steam/steam.exe"),
    )
}

pub fn installed(data: &DataDir, env: &Env) -> bool {
    steam_exe(data, env).is_ok_and(|p| p.is_file())
}

pub async fn install(data: &DataDir, env: &Env, url: &str) -> Result<()> {
    if installed(data, env) {
        bail!("Steam is already installed in {:?}", env.name);
    }
    // inside drive C: so that Wine finds it without drive Z:
    let dir = data.guard(&env.prefix().join("drive_c/torkel"))?;
    fs::create_dir_all(&dir)?;
    let file = dir.join("SteamSetup.exe");
    let downloaded = crate::runtime::download_capped(url, &file, INSTALLER_MAX_BYTES).await;
    if downloaded.is_err() || !fs::read(&file)?.starts_with(b"MZ") {
        let _ = fs::remove_file(&file);
        bail!("downloaded Steam installer is not a Windows program");
    }
    let mut c = env::wine(data, env)?;
    c.args([r"C:\torkel\SteamSetup.exe", "/S"]);
    let status = c.status().context("cannot start wine")?;
    env::wait(data, env)?;
    let _ = fs::remove_file(&file);
    env::isolate(data, env)?;
    if !installed(data, env) {
        bail!("Steam installer ended ({status}) but steam.exe is missing");
    }
    Ok(())
}

/// Start Steam in the background; returns the process id. Output goes to the environment's `wine.log`.
pub fn start(data: &DataDir, env: &Env, extra: &[String]) -> Result<u32> {
    if !installed(data, env) {
        bail!(
            "Steam is not installed in {:?}; run `torkel steam install {}`",
            env.name,
            env.name
        );
    }
    env::isolate(data, env)?;
    crate::renderer::apply(data, env)?;
    let mut c = env::wine(data, env)?;
    c.arg(STEAM_EXE).args(START_ARGS).args(extra);
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    Ok(c.spawn().context("cannot start wine")?.id())
}

pub fn stop(data: &DataDir, env: &Env) -> Result<()> {
    env::stop(data, env)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::tests::fake;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

    async fn server(body: &[u8]) -> MockServer {
        let s = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(body))
            .mount(&s)
            .await;
        s
    }

    #[tokio::test]
    async fn install_start_stop() {
        let (_t, d) = fake();
        let e = env::create(&d, "main", "rt").unwrap();
        assert!(start(&d, &e, &[]).is_err());
        let s = server(b"MZ fake installer").await;
        install(&d, &e, &s.uri()).await.unwrap();
        assert!(installed(&d, &e));
        assert!(!e.prefix().join("drive_c/torkel/SteamSetup.exe").exists());
        assert!(install(&d, &e, &s.uri()).await.is_err());

        start(&d, &e, &["-silent".into()]).unwrap();
        let calls = e.prefix().join("calls.txt");
        let want = format!("{STEAM_EXE} -cef-disable-gpu -cef-disable-gpu-compositing -silent\n");
        for _ in 0..50 {
            if fs::read_to_string(&calls).unwrap().ends_with(&want) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(fs::read_to_string(&calls).unwrap().ends_with(&want));
        stop(&d, &e).unwrap();
        assert!(
            fs::read_to_string(e.prefix().join("server.txt"))
                .unwrap()
                .ends_with("-k\n")
        );
    }

    #[tokio::test]
    async fn download_is_capped() {
        let t = tempfile::tempdir().unwrap();
        let s = server(b"12345").await;
        let file = t.path().join("f");
        assert!(
            crate::runtime::download_capped(&s.uri(), &file, 4)
                .await
                .is_err()
        );
        crate::runtime::download_capped(&s.uri(), &file, 5)
            .await
            .unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"12345");
    }

    #[tokio::test]
    async fn install_rejects_non_program() {
        let (_t, d) = fake();
        let e = env::create(&d, "main", "rt").unwrap();
        let s = server(b"<html>blocked</html>").await;
        assert!(install(&d, &e, &s.uri()).await.is_err());
        assert!(!installed(&d, &e));
        assert!(!e.prefix().join("drive_c/torkel/SteamSetup.exe").exists());
    }
}
