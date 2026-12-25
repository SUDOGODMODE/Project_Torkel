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
    c.envs(crate::renderer::settings(data, env));
    // winemenubuilder would create launchers in the user's home, outside the data folder.
    // Nothing else belongs here: this variable overrules the per-program registry entries.
    c.env("WINEDLLOVERRIDES", "winemenubuilder.exe=d");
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

pub(crate) fn run(mut c: Command, what: &str) -> Result<()> {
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
    let users = data.guard(&env.prefix())?.join("drive_c/users");
    for p in outside_links(data, env)? {
        fs::remove_file(&p)?;
        // a user folder stays usable as an ordinary folder; a drive letter just goes
        if p.starts_with(&users) {
            fs::create_dir(&p)?;
        }
    }
    Ok(())
}

/// Symlinks in the environment that lead out of the data folder: drive letters and user folders.
fn outside_links(data: &DataDir, env: &Env) -> Result<Vec<PathBuf>> {
    let prefix = data.guard(&env.prefix())?;
    let mut out = Vec::new();
    collect_links(data, &prefix.join("dosdevices"), 0, &mut out)?;
    collect_links(data, &prefix.join("drive_c/users"), 3, &mut out)?;
    Ok(out)
}

fn collect_links(data: &DataDir, dir: &Path, depth: u32, out: &mut Vec<PathBuf>) -> Result<()> {
    let Ok(rd) = fs::read_dir(dir) else {
        return Ok(());
    };
    for e in rd {
        let p = e?.path();
        if p.is_symlink() {
            if data.guard(&p).is_err() {
                out.push(p);
            }
        } else if p.is_dir() && depth > 0 {
            collect_links(data, &p, depth - 1, out)?;
        }
    }
    Ok(())
}

#[derive(serde::Serialize)]
pub struct Isolation {
    pub env: String,
    /// Nothing in the environment leads out of the data folder and only the user can read it.
    pub ok: bool,
    pub links_outside: Vec<PathBuf>,
    pub drives: Vec<String>,
    /// The data folder is closed to other users of the Mac.
    pub private: bool,
}

/// Read-only check that the environment is still cut off from the rest of the Mac.
pub fn check(data: &DataDir, env: &Env) -> Result<Isolation> {
    use std::os::unix::fs::PermissionsExt;
    let links_outside = outside_links(data, env)?;
    let mut drives: Vec<String> = fs::read_dir(env.prefix().join("dosdevices"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    drives.sort();
    let private = fs::metadata(data.root())?.permissions().mode() & 0o077 == 0;
    Ok(Isolation {
        env: env.name.clone(),
        ok: links_outside.is_empty() && private,
        links_outside,
        drives,
        private,
    })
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
    fn check_reports_links_that_lead_outside() {
        let (_t, d) = fake();
        let env = create(&d, "main", "rt").unwrap();
        // every changing command takes the lock, which closes the data folder to other users
        drop(d.lock().unwrap());
        let report = check(&d, &env).unwrap();
        assert!(report.ok && report.private && report.links_outside.is_empty());
        assert_eq!(report.drives, ["c:"]);

        let z = env.prefix().join("dosdevices/z:");
        symlink("/", &z).unwrap();
        let report = check(&d, &env).unwrap();
        assert!(!report.ok);
        assert_eq!(report.links_outside, std::slice::from_ref(&z));
        // the check only reads: the link is still there
        assert!(z.is_symlink());

        isolate(&d, &env).unwrap();
        assert!(check(&d, &env).unwrap().ok);
        fs::set_permissions(d.root(), fs::Permissions::from_mode(0o755)).unwrap();
        let report = check(&d, &env).unwrap();
        assert!(!report.ok && !report.private);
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
        // nothing else: this variable would overrule the per-program registry entries
        assert!(boot.contains("WINEDLLOVERRIDES=winemenubuilder.exe=d\n"));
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
