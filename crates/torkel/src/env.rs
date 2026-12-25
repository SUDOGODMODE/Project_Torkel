//! Windows environments ("prefixes"): one folder per environment under `envs/`,
//! each bound to one installed runtime.
use crate::paths::DataDir;
use crate::runtime::valid_name;
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(serde::Serialize)]
pub struct Env {
    pub name: String,
    pub runtime: String,
    pub path: PathBuf,
}

impl Env {
    pub fn prefix(&self) -> PathBuf {
        self.path.join("prefix")
    }
}

fn env_dir(data: &DataDir, name: &str) -> Result<PathBuf> {
    if !valid_name(name) {
        bail!("invalid environment name {name:?}");
    }
    data.guard(&data.root().join("envs").join(name))
}

pub fn get(data: &DataDir, name: &str) -> Result<Env> {
    let path = env_dir(data, name)?;
    let runtime = fs::read_to_string(path.join("runtime"))
        .with_context(|| format!("environment {name:?} does not exist"))?
        .trim()
        .to_string();
    if !valid_name(&runtime) {
        bail!("environment {name:?} names an invalid runtime");
    }
    Ok(Env {
        name: name.to_string(),
        runtime,
        path,
    })
}

pub fn list(data: &DataDir) -> Result<Vec<Env>> {
    let dir = data.guard(&data.root().join("envs"))?;
    let rd = match fs::read_dir(&dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e).with_context(|| format!("cannot read {}", dir.display())),
    };
    let mut out = Vec::new();
    for e in rd {
        let name = e?.file_name().to_string_lossy().into_owned();
        if let Ok(env) = get(data, &name) {
            out.push(env);
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

// shortcut: Whisky layout (Wine/bin) only, add a per-source layout when a second source arrives
fn bin(data: &DataDir, env: &Env, program: &str) -> Result<PathBuf> {
    let p = data.guard(
        &data
            .runtimes()
            .join(&env.runtime)
            .join("Wine/bin")
            .join(program),
    )?;
    if !p.is_file() {
        bail!(
            "runtime {:?} is not installed ({} missing)",
            env.runtime,
            p.display()
        );
    }
    Ok(p)
}

fn command(data: &DataDir, env: &Env, program: &str) -> Result<Command> {
    let mut c = Command::new(bin(data, env, program)?);
    c.env("WINEPREFIX", data.guard(&env.prefix())?)
        .env("WINEDEBUG", "fixme-all")
        .env("WINEMSYNC", "1")
        .env("WINEESYNC", "1");
    let (vars, overrides) = crate::renderer::settings(data, env);
    c.envs(vars);
    // winemenubuilder would create launchers in the user's home, outside the data folder
    c.env(
        "WINEDLLOVERRIDES",
        format!("winemenubuilder.exe=d{overrides}"),
    );
    // Wine is noisy; its output goes to a log so that Torkel's own output stays clean
    let log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(data.guard(&env.path.join("wine.log"))?)?;
    c.stdin(Stdio::null()).stdout(log.try_clone()?).stderr(log);
    Ok(c)
}

/// A `wine64` call inside this environment; arguments are added by the caller.
pub fn wine(data: &DataDir, env: &Env) -> Result<Command> {
    command(data, env, "wine64")
}

fn run(mut c: Command, what: &str) -> Result<()> {
    let status = c.status().with_context(|| format!("cannot start {what}"))?;
    if !status.success() {
        bail!("{what} failed ({status})");
    }
    Ok(())
}

/// Wine links the prefix to the Mac: user folders (Desktop, Documents, ...) as symlinks into the
/// home folder and drive `Z:` as `/`. Both are cut so that nothing in the environment can reach
/// outside the data folder (native Steam included).
pub fn isolate(data: &DataDir, env: &Env) -> Result<()> {
    let prefix = data.guard(&env.prefix())?;
    let devices = prefix.join("dosdevices");
    if let Ok(rd) = fs::read_dir(&devices) {
        for e in rd {
            let p = e?.path();
            if p.is_symlink() && data.guard(&p).is_err() {
                fs::remove_file(&p)?;
            }
        }
    }
    cut_links(data, &prefix.join("drive_c/users"), 3)
}

fn cut_links(data: &DataDir, dir: &Path, depth: u32) -> Result<()> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Ok(());
    };
    for e in rd {
        let p = e?.path();
        if p.is_symlink() {
            if data.guard(&p).is_err() {
                fs::remove_file(&p)?;
                fs::create_dir(&p)?;
            }
        } else if p.is_dir() && depth > 0 {
            cut_links(data, &p, depth - 1)?;
        }
    }
    Ok(())
}

pub fn create(data: &DataDir, name: &str, runtime: &str) -> Result<Env> {
    let path = env_dir(data, name)?;
    if !valid_name(runtime) {
        bail!("invalid runtime name {runtime:?}");
    }
    if path.symlink_metadata().is_ok() {
        bail!("environment {name:?} already exists");
    }
    let env = Env {
        name: name.to_string(),
        runtime: runtime.to_string(),
        path,
    };
    bin(data, &env, "wine64")?;
    fs::create_dir_all(env.prefix())?;
    fs::write(env.path.join("runtime"), runtime)?;
    let result = (|| {
        let mut boot = wine(data, &env)?;
        boot.args(["wineboot", "--init"]);
        run(boot, "wineboot")?;
        wait(data, &env)?;
        isolate(data, &env)?;
        let mut cfg = wine(data, &env)?;
        cfg.args(["winecfg", "/v", "win10"]);
        run(cfg, "winecfg")?;
        wait(data, &env)
    })();
    if let Err(e) = result {
        let _ = stop(data, &env);
        let _ = fs::remove_dir_all(&env.path);
        return Err(e);
    }
    Ok(env)
}

/// Wait until all Wine processes of this environment have ended.
pub fn wait(data: &DataDir, env: &Env) -> Result<()> {
    let mut c = command(data, env, "wineserver")?;
    c.arg("-w");
    run(c, "wineserver -w")
}

/// End all Wine processes of this environment.
pub fn stop(data: &DataDir, env: &Env) -> Result<()> {
    let mut c = command(data, env, "wineserver")?;
    c.arg("-k");
    // exit code is non-zero when nothing was running; that is not an error
    c.status().context("cannot start wineserver")?;
    Ok(())
}

pub fn remove(data: &DataDir, name: &str) -> Result<()> {
    let env = get(data, name)?;
    let _ = stop(data, &env);
    // remove_dir_all does not follow symlinks
    fs::remove_dir_all(&env.path)?;
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    const FAKE_WINE: &str = r#"#!/bin/sh
case "$1" in
  wineboot)
    mkdir -p "$WINEPREFIX/drive_c/users/u" "$WINEPREFIX/dosdevices"
    ln -s ../drive_c "$WINEPREFIX/dosdevices/c:"
    ln -s / "$WINEPREFIX/dosdevices/z:"
    ln -s "$HOME" "$WINEPREFIX/drive_c/users/u/Documents"
    env | grep '^WINE' | sort > "$WINEPREFIX/boot-env.txt" ;;
  *SteamSetup.exe)
    mkdir -p "$WINEPREFIX/drive_c/Program Files (x86)/Steam"
    echo MZ > "$WINEPREFIX/drive_c/Program Files (x86)/Steam/steam.exe" ;;
esac
echo "$*" >> "$WINEPREFIX/calls.txt"
"#;

    /// Data folder with a fake runtime `rt` whose wine64 and wineserver are shell scripts.
    pub(crate) fn fake() -> (tempfile::TempDir, DataDir) {
        let t = tempfile::tempdir().unwrap();
        let d = DataDir::at(t.path().join("data")).unwrap();
        let bin = d.runtimes().join("rt/Wine/bin");
        fs::create_dir_all(&bin).unwrap();
        for (name, body) in [
            ("wine64", FAKE_WINE),
            (
                "wineserver",
                "#!/bin/sh\necho \"$*\" >> \"$WINEPREFIX/server.txt\"\n",
            ),
        ] {
            fs::write(bin.join(name), body).unwrap();
            fs::set_permissions(bin.join(name), fs::Permissions::from_mode(0o755)).unwrap();
        }
        (t, d)
    }

    #[test]
    fn create_boots_and_isolates() {
        let (_t, d) = fake();
        let env = create(&d, "main", "rt").unwrap();
        let p = env.prefix();
        assert!(p.join("dosdevices/c:").is_symlink());
        assert!(p.join("dosdevices/z:").symlink_metadata().is_err());
        let docs = p.join("drive_c/users/u/Documents");
        assert!(docs.is_dir() && !docs.is_symlink());
        let boot = fs::read_to_string(p.join("boot-env.txt")).unwrap();
        assert!(boot.contains("WINEDLLOVERRIDES=winemenubuilder.exe=d"));
        assert!(boot.contains(&format!("WINEPREFIX={}", p.display())));
        let calls = fs::read_to_string(p.join("calls.txt")).unwrap();
        assert_eq!(calls, "wineboot --init\nwinecfg /v win10\n");
        assert_eq!(list(&d).unwrap().len(), 1);
        assert_eq!(get(&d, "main").unwrap().runtime, "rt");
    }

    #[test]
    fn create_refuses_existing_bad_names_and_missing_runtime() {
        let (_t, d) = fake();
        create(&d, "main", "rt").unwrap();
        assert!(create(&d, "main", "rt").is_err());
        assert!(create(&d, "../x", "rt").is_err());
        assert!(create(&d, ".x", "rt").is_err());
        assert!(create(&d, "b", "../rt").is_err());
        assert!(create(&d, "c", "nope").is_err());
        assert!(!d.root().join("envs/c").exists());
    }

    #[test]
    fn remove_deletes_env_but_not_link_targets() {
        let (t, d) = fake();
        let env = create(&d, "main", "rt").unwrap();
        let outside = t.path().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("keep"), "x").unwrap();
        symlink(&outside, env.prefix().join("drive_c/link")).unwrap();
        remove(&d, "main").unwrap();
        assert!(!env.path.exists());
        assert!(outside.join("keep").exists());
        assert!(remove(&d, "main").is_err());
        assert!(d.runtimes().join("rt").exists());
    }
}
