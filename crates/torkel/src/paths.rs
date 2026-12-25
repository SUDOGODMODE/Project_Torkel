use anyhow::{Result, bail};
use std::path::{Component, Path, PathBuf};

/// Absolute form of `path` without creating anything: the nearest existing ancestor is
/// canonicalized (symlinks resolved), the not-yet-existing rest is appended. `..` is rejected.
fn resolve_path(path: &Path) -> Result<PathBuf> {
    if !path.is_absolute() {
        bail!("path must be absolute: {}", path.display());
    }
    if path.components().any(|c| c == Component::ParentDir) {
        bail!("path contains '..': {}", path.display());
    }
    let mut existing = path;
    let mut rest = Vec::new();
    loop {
        match existing.canonicalize() {
            Ok(real) => {
                let full = rest.iter().rev().fold(real, |acc, c| acc.join(c));
                // firmlink: /System/Volumes/Data/X is the same folder as /X, canonicalize keeps both
                return Ok(match full.strip_prefix("/System/Volumes/Data") {
                    Ok(rest) => Path::new("/").join(rest),
                    Err(_) => full,
                });
            }
            Err(_) if existing.symlink_metadata().is_ok() => {
                bail!("dangling symlink in path: {}", existing.display())
            }
            Err(_) => {
                let (Some(parent), Some(name)) = (existing.parent(), existing.file_name()) else {
                    bail!("no existing ancestor: {}", path.display());
                };
                rest.push(name);
                existing = parent;
            }
        }
    }
}

/// The native Steam locations Torkel must never write to.
fn forbidden() -> Vec<PathBuf> {
    let mut v = vec![PathBuf::from("/Applications/Steam.app")];
    if let Some(home) = dirs::home_dir() {
        v.push(home.join("Library/Application Support/Steam"));
    }
    v
}

pub struct DataDir {
    root: PathBuf,
}

impl DataDir {
    pub fn resolve() -> Result<DataDir> {
        match std::env::var_os("TORKEL_DATA_DIR") {
            Some(dir) => Self::at(PathBuf::from(dir)),
            None => {
                let home = dirs::home_dir().ok_or_else(|| anyhow::anyhow!("no home directory"))?;
                Self::at(home.join("Library/Application Support/Torkel"))
            }
        }
    }
    pub fn at(root: PathBuf) -> Result<DataDir> {
        let root = resolve_path(&root)?;
        for f in forbidden() {
            let f = resolve_path(&f)?;
            if root.starts_with(&f) || f.starts_with(&root) {
                bail!(
                    "data folder {} overlaps native Steam ({})",
                    root.display(),
                    f.display()
                );
            }
        }
        Ok(DataDir { root })
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn runtimes(&self) -> PathBuf {
        self.root.join("runtimes")
    }
    pub fn cache(&self) -> PathBuf {
        self.root.join("cache")
    }
    /// Create the data folder (private to the user) and take the lock that keeps two Torkel
    /// processes from changing it at the same time. The lock ends when the file is dropped.
    pub fn lock(&self) -> Result<std::fs::File> {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(&self.root)?;
        std::fs::set_permissions(&self.root, std::fs::Permissions::from_mode(0o700))?;
        let file = std::fs::File::create(self.guard(&self.root.join(".lock"))?)?;
        if file.try_lock().is_err() {
            bail!("another Torkel command is still running; try again when it has finished");
        }
        Ok(file)
    }
    pub fn guard(&self, path: &Path) -> Result<PathBuf> {
        let p = resolve_path(path)?;
        if !p.starts_with(&self.root) {
            bail!(
                "{} is outside the data folder {}",
                path.display(),
                self.root.display()
            );
        }
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn data() -> (tempfile::TempDir, DataDir) {
        let t = tempfile::tempdir().unwrap();
        let d = DataDir::at(t.path().join("data")).unwrap();
        (t, d)
    }

    #[test]
    fn guard_accepts_inside() {
        let (_t, d) = data();
        let p = d.guard(&d.runtimes().join("x/y")).unwrap();
        assert!(p.starts_with(d.root()));
    }

    #[test]
    fn guard_rejects_outside() {
        let (t, d) = data();
        assert!(d.guard(&t.path().join("other")).is_err());
        assert!(d.guard(Path::new("/etc/passwd")).is_err());
    }

    #[test]
    fn lock_is_exclusive_and_folder_private() {
        use std::os::unix::fs::PermissionsExt;
        let (_t, d) = data();
        let first = d.lock().unwrap();
        assert!(d.lock().is_err());
        drop(first);
        d.lock().unwrap();
        let mode = std::fs::metadata(d.root()).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }

    #[test]
    fn guard_rejects_dotdot() {
        let (_t, d) = data();
        assert!(d.guard(&d.root().join("runtimes/../../x")).is_err());
    }

    #[test]
    fn guard_rejects_symlink_escape() {
        let (t, d) = data();
        let other = t.path().join("other");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::create_dir_all(d.root()).unwrap();
        symlink(&other, d.root().join("link")).unwrap();
        assert!(d.guard(&d.root().join("link/file")).is_err());
    }

    #[test]
    fn at_refuses_native_steam_dir() {
        let steam = dirs::home_dir()
            .unwrap()
            .join("Library/Application Support/Steam");
        assert!(DataDir::at(steam.clone()).is_err());
        assert!(DataDir::at(steam.join("sub")).is_err());
        assert!(DataDir::at(PathBuf::from("/Applications/Steam.app/Contents")).is_err());
    }

    #[test]
    fn at_refuses_firmlink_spelling() {
        let data = Path::new("/System/Volumes/Data");
        let home = dirs::home_dir().unwrap();
        let steam = home.join("Library/Application Support/Steam/x");
        let via_data = data.join(steam.strip_prefix("/").unwrap());
        assert!(DataDir::at(via_data).is_err());
        assert!(DataDir::at(data.join("Applications/Steam.app/x")).is_err());
        assert!(DataDir::at(data.to_path_buf()).is_err());
    }

    #[test]
    fn at_refuses_ancestor_of_steam() {
        assert!(DataDir::at(dirs::home_dir().unwrap()).is_err());
        assert!(DataDir::at(PathBuf::from("/")).is_err());
    }
}
