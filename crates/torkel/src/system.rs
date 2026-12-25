use crate::paths::DataDir;
use std::process::Command;

#[derive(serde::Serialize)]
pub struct CheckReport {
    pub apple_silicon: bool,
    pub macos_version: Option<String>,
    pub rosetta: bool,
    pub free_bytes: Option<u64>,
    pub ok: bool,
}

pub fn check(data: &DataDir) -> CheckReport {
    let apple_silicon = std::env::consts::OS == "macos" && std::env::consts::ARCH == "aarch64";
    let macos_version = Command::new("/usr/bin/sw_vers")
        .arg("-productVersion")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let rosetta = Command::new("/usr/bin/arch")
        .args(["-x86_64", "/usr/bin/true"])
        .status()
        .is_ok_and(|s| s.success());
    let free_bytes = data
        .root()
        .ancestors()
        .find(|p| p.exists())
        .and_then(|p| fs4::available_space(p).ok());
    CheckReport {
        apple_silicon,
        macos_version,
        rosetta,
        free_bytes,
        ok: apple_silicon && rosetta,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_reports_this_machine() {
        let t = tempfile::tempdir().unwrap();
        let d = DataDir::at(t.path().join("data")).unwrap();
        let r = check(&d);
        assert!(r.apple_silicon);
        assert!(r.macos_version.is_some_and(|v| !v.is_empty()));
        assert!(r.free_bytes.is_some_and(|n| n > 0));
    }
}
