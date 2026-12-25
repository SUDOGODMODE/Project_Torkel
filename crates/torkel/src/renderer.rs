//! Which layer translates Direct3D to Metal in an environment.
//!
//! - `wine`: Wine's own translation (default).
//! - `dxmt`: DXMT, Direct3D 10/11. Ships with the runtime.
//! - `dxvk`: DXVK, Direct3D 10/11 over Vulkan. Ships with the runtime. The only layer on
//!   which Chromium-based windows such as Steam's own are known to draw.
//! - `d3dmetal`: Apple's D3DMetal, Direct3D 11/12. The user imports it from their own copy of
//!   Apple's Game Porting Toolkit; Torkel never downloads or redistributes it.
//!
//! Steam's own programs always get DXVK, whatever the environment uses: Steam's window is a
//! Chromium browser and stays black on the other layers. Wine reads the DLL overrides from the
//! registry, because only there they can differ per program.
//!
//! File layout and settings follow the runtime's own `Wine/lib/external/README` and the
//! launcher it was built for (frankea/Whisky).
use crate::env::Env;
use crate::paths::DataDir;
use crate::runtime::valid_name;
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Renderer {
    Wine,
    Dxmt,
    Dxvk,
    D3dMetal,
}

impl Renderer {
    pub fn name(self) -> &'static str {
        match self {
            Renderer::Wine => "wine",
            Renderer::Dxmt => "dxmt",
            Renderer::Dxvk => "dxvk",
            Renderer::D3dMetal => "d3dmetal",
        }
    }
    pub fn parse(s: &str) -> Result<Renderer> {
        [
            Renderer::Wine,
            Renderer::Dxmt,
            Renderer::Dxvk,
            Renderer::D3dMetal,
        ]
        .into_iter()
        .find(|r| r.name() == s)
        .with_context(|| format!("unknown renderer {s:?} (wine, dxmt, dxvk, d3dmetal)"))
    }
    /// The runtime folder with this renderer's own DLLs and the names it may replace.
    fn payload(self) -> Option<(&'static str, &'static [&'static str])> {
        match self {
            Renderer::Dxmt => Some(("DXMT", &DXMT_DLLS)),
            Renderer::Dxvk => Some(("DXVK", &DXVK_DLLS)),
            Renderer::Wine | Renderer::D3dMetal => None,
        }
    }
}

/// Direct3D DLLs Wine copies into every environment; a renderer change puts them back first.
const WINE_DLLS: [&str; 6] = [
    "d3d10.dll",
    "d3d10core.dll",
    "d3d11.dll",
    "d3d12.dll",
    "dxgi.dll",
    "winemetal.dll",
];
const DXMT_DLLS: [&str; 4] = ["d3d11.dll", "dxgi.dll", "d3d10core.dll", "winemetal.dll"];
/// DXVK ships only some of these per architecture; a missing one stays Wine's own.
const DXVK_DLLS: [&str; 3] = ["d3d11.dll", "dxgi.dll", "d3d10core.dll"];
/// Apple's Windows-side DLLs that replace Wine's, and their macOS-side counterparts.
const D3DMETAL_DLLS: [&str; 4] = ["d3d10.dll", "d3d11.dll", "d3d12.dll", "dxgi.dll"];
const D3DMETAL_UNIX: [&str; 4] = ["d3d10.so", "d3d11.so", "d3d12.so", "dxgi.so"];
/// Every DLL name Torkel sets or takes back in the registry.
const OVERRIDE_NAMES: [&str; 5] = ["d3d10core", "d3d11", "d3d12", "dxgi", "winemetal"];
pub(crate) const STEAM_DIR: &str = "drive_c/Program Files (x86)/Steam";
/// Steam's 64-bit programs that draw, and the folders (below Steam's) they start from.
// shortcut: fixed names as Valve ships them in 12.2026; if Steam's window turns black after a
// Steam update, look for new program or folder names first
const STEAM_PROGRAMS: [&str; 3] = ["steam.exe", "steamwebhelper.exe", "gameoverlayui64.exe"];
const STEAM_PROGRAM_DIRS: [&str; 3] = ["", "bin/cef/cef.win64", "bin/cef/cef.win7x64"];
const REG_FILE: &str = "drive_c/torkel/renderer.reg";
/// Must be a symlink, never a copy: the library finds the framework relative to its own place.
const D3DMETAL_LINK: &str = "../../external/libd3dshared.dylib";

fn runtime_dir(data: &DataDir, runtime: &str) -> Result<PathBuf> {
    if !valid_name(runtime) {
        bail!("invalid runtime name {runtime:?}");
    }
    let dir = data.guard(&data.runtimes().join(runtime))?;
    if !dir.is_dir() {
        bail!("runtime {runtime:?} is not installed");
    }
    Ok(dir)
}

fn shared_library(runtime_dir: &Path) -> PathBuf {
    runtime_dir.join("Wine/lib/external/libd3dshared.dylib")
}

pub fn d3dmetal_imported(data: &DataDir, runtime: &str) -> bool {
    runtime_dir(data, runtime).is_ok_and(|d| {
        shared_library(&d).is_file() && d.join("Wine/lib/wine/x86_64-unix/dxgi.so").is_symlink()
    })
}

/// Apple's own code is signed with Apple's root certificate. Read-only check.
fn apple_signed(path: &Path) -> bool {
    Command::new("codesign")
        .args(["--verify", "--deep", "-R=anchor apple"])
        .arg(path)
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Copy D3DMetal from the user's own Game Porting Toolkit into an installed runtime.
/// `source` is the mounted disk image, its `redist` folder or its `redist/lib` folder.
pub fn import_d3dmetal(
    data: &DataDir,
    runtime: &str,
    source: &Path,
    check_signature: bool,
) -> Result<()> {
    let rt = runtime_dir(data, runtime)?;
    let lib = [
        source.join("redist/lib"),
        source.join("lib"),
        source.to_path_buf(),
    ]
    .into_iter()
    .find(|l| l.join("external/libd3dshared.dylib").is_file())
    .with_context(|| {
        format!(
            "no Game Porting Toolkit found in {} (expected redist/lib/external/libd3dshared.dylib)",
            source.display()
        )
    })?;
    let external = lib.join("external");
    let windows = lib.join("wine/x86_64-windows");
    if !external.join("D3DMetal.framework").is_dir() {
        bail!(
            "external/D3DMetal.framework is missing in {}",
            lib.display()
        );
    }
    for name in D3DMETAL_DLLS {
        if !windows.join(name).is_file() {
            bail!("wine/x86_64-windows/{name} is missing in {}", lib.display());
        }
    }
    if check_signature {
        for item in ["libd3dshared.dylib", "D3DMetal.framework"] {
            if !apple_signed(&external.join(item)) {
                bail!("{item} is not signed by Apple; nothing was changed");
            }
        }
    }

    let wine_lib = data.guard(&rt.join("Wine/lib"))?;
    let pe = wine_lib.join("wine/x86_64-windows");
    let unix = wine_lib.join("wine/x86_64-unix");
    if !pe.is_dir() || !unix.is_dir() {
        bail!("runtime {runtime:?} has an unknown layout");
    }
    for name in D3DMETAL_DLLS {
        let target = pe.join(name);
        let backup = pe.join(format!("{name}.wine-original"));
        // keep Wine's own DLL once; a second import must not overwrite it with Apple's
        if target.exists() && !backup.exists() {
            fs::rename(&target, &backup)?;
        }
        fs::copy(windows.join(name), &target)?;
    }
    let dest = wine_lib.join("external");
    if dest.symlink_metadata().is_ok() {
        fs::remove_dir_all(&dest)?;
    }
    // cp -R keeps the symlinks inside the framework; std has no recursive copy
    let status = Command::new("cp")
        .arg("-R")
        .arg(&external)
        .arg(&dest)
        .status()?;
    if !status.success() {
        bail!("copying {} failed", external.display());
    }
    for name in D3DMETAL_UNIX {
        let link = unix.join(name);
        if link.symlink_metadata().is_ok() {
            fs::remove_file(&link)?;
        }
        std::os::unix::fs::symlink(D3DMETAL_LINK, &link)?;
    }
    Ok(())
}

pub fn get(env: &Env) -> Renderer {
    fs::read_to_string(env.path.join("renderer"))
        .ok()
        .and_then(|s| Renderer::parse(s.trim()).ok())
        .unwrap_or(Renderer::Wine)
}

/// A DLL built as part of Wine carries this marker; DXMT's replacements must not.
fn is_wine_builtin(dll: &Path) -> bool {
    fs::read(dll).is_ok_and(|b| b.get(0x40..0x50) == Some(b"Wine builtin DLL".as_slice()))
}

pub fn set(data: &DataDir, env: &Env, renderer: Renderer) -> Result<()> {
    let rt = runtime_dir(data, &env.runtime)?;
    match renderer {
        Renderer::Wine => {}
        Renderer::Dxmt => {
            for name in DXMT_DLLS {
                if !rt.join("DXMT/x64").join(name).is_file() {
                    bail!(
                        "runtime {:?} ships no DXMT (DXMT/x64/{name} missing)",
                        env.runtime
                    );
                }
            }
            if is_wine_builtin(&rt.join("DXMT/x64/d3d11.dll")) {
                bail!(
                    "runtime {:?} ships a DXMT build that cannot be enabled per environment",
                    env.runtime
                );
            }
        }
        Renderer::Dxvk => {
            if !rt.join("DXVK/x64/d3d11.dll").is_file() {
                bail!(
                    "runtime {:?} ships no DXVK (DXVK/x64/d3d11.dll missing)",
                    env.runtime
                );
            }
        }
        Renderer::D3dMetal => {
            if !d3dmetal_imported(data, &env.runtime) {
                bail!(
                    "D3DMetal is not imported into runtime {:?}; run `torkel runtime d3dmetal {} <path>` first",
                    env.runtime,
                    env.runtime
                );
            }
        }
    }
    fs::write(data.guard(&env.path.join("renderer"))?, renderer.name())?;
    apply(data, env)
}

/// Put the Direct3D DLLs of the chosen renderer into the environment. Wine keeps real copies
/// of its DLLs there and loads those, so they have to follow the runtime and the choice.
pub fn apply(data: &DataDir, env: &Env) -> Result<()> {
    let rt = runtime_dir(data, &env.runtime)?;
    let windows = data.guard(&env.prefix().join("drive_c/windows"))?;
    let payload = get(env).payload();
    for (sys, wine, arch) in [
        ("system32", "Wine/lib/wine/x86_64-windows", "x64"),
        ("syswow64", "Wine/lib/wine/i386-windows", "x32"),
    ] {
        let sys = windows.join(sys);
        if !sys.is_dir() {
            continue;
        }
        for name in WINE_DLLS {
            let own = payload
                .filter(|(_, names)| names.contains(&name))
                .map(|(dir, _)| rt.join(dir).join(arch).join(name))
                .filter(|p| p.is_file());
            let from = own.unwrap_or_else(|| rt.join(wine).join(name));
            if from.is_file() {
                fs::copy(&from, data.guard(&sys.join(name))?)?;
            }
        }
    }
    // Windows looks for a DLL next to the program first: DXVK there serves Steam alone
    let steam = env.prefix().join(STEAM_DIR);
    for dir in STEAM_PROGRAM_DIRS {
        let dir = data.guard(&steam.join(dir))?;
        for name in ["d3d10core.dll", "d3d11.dll"] {
            let from = rt.join("DXVK/x64").join(name);
            if dir.is_dir() && from.is_file() {
                // the file itself is checked too: it could be a link that leads outside
                fs::copy(&from, data.guard(&dir.join(name))?)?;
            }
        }
    }
    let reg = data.guard(&env.prefix().join(REG_FILE))?;
    fs::create_dir_all(reg.parent().context("no parent folder")?)?;
    fs::write(&reg, registry(data, env))?;
    let mut c = crate::env::wine(data, env)?;
    c.args(["regedit", "/S", r"C:\torkel\renderer.reg"]);
    crate::env::run(c, "regedit")
}

/// The DLL overrides as a registry file: one block for every program (games) and one per Steam
/// program. A name without an override is deleted, so nothing of a former renderer stays.
pub fn registry(data: &DataDir, env: &Env) -> String {
    let native = "\"native,builtin\"";
    // DXMT and DXVK have no Direct3D 12; Apple's must not be picked up half-way
    let d3d12 = if d3dmetal_imported(data, &env.runtime) {
        "\"\""
    } else {
        "-"
    };
    let value = |name: &str| match (get(env), name) {
        (Renderer::Dxmt | Renderer::Dxvk, "d3d10core" | "d3d11" | "dxgi") => native,
        (Renderer::Dxmt | Renderer::Dxvk, "d3d12") => d3d12,
        (Renderer::Dxmt, "winemetal") => "\"builtin\"",
        _ => "-",
    };
    let mut reg = String::from("REGEDIT4\n\n[HKEY_CURRENT_USER\\Software\\Wine\\DllOverrides]\n");
    for name in OVERRIDE_NAMES {
        reg += &format!("\"{name}\"={}\n", value(name));
    }
    for program in STEAM_PROGRAMS {
        // DXVK pairs with Wine's own dxgi, never with the one a renderer put into system32
        // shortcut: with D3DMetal imported Wine's own dxgi is Apple's; not tested, needs Apple's
        // toolkit on the machine
        reg += &format!(
            "\n[HKEY_CURRENT_USER\\Software\\Wine\\AppDefaults\\{program}\\DllOverrides]\n\"d3d10core\"={native}\n\"d3d11\"={native}\n\"dxgi\"=\"builtin\"\n"
        );
    }
    reg
}

/// Environment variables Wine needs for the chosen renderer.
pub fn settings(data: &DataDir, env: &Env) -> Vec<(&'static str, String)> {
    let mut vars = Vec::new();
    if d3dmetal_imported(data, &env.runtime)
        && let Ok(rt) = runtime_dir(data, &env.runtime)
    {
        // Wine loads Apple's library from this path only; set for every renderer because a
        // game started from Steam inherits Steam's settings
        vars.push((
            "CX_APPLEGPTK_LIBD3DSHARED_PATH",
            shared_library(&rt).to_string_lossy().into_owned(),
        ));
    }
    match get(env) {
        Renderer::Wine => vars.push(("WINED3DMETAL", "0".into())),
        Renderer::D3dMetal => vars.push(("CX_ACTIVE_GRAPHICS_BACKEND", "d3dmetal".into())),
        Renderer::Dxmt | Renderer::Dxvk => {}
    }
    vars
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::{self, tests::fake};

    /// Fake runtime `rt` with Wine DLLs, a DXMT payload and an environment `main`.
    fn setup() -> (tempfile::TempDir, DataDir, Env) {
        let (t, d) = fake();
        let rt = d.runtimes().join("rt");
        for (dir, tag) in [
            ("Wine/lib/wine/x86_64-windows", "wine64"),
            ("Wine/lib/wine/i386-windows", "wine32"),
            ("DXMT/x64", "dxmt64"),
            ("DXMT/x32", "dxmt32"),
            ("DXVK/x64", "dxvk64"),
            ("DXVK/x32", "dxvk32"),
        ] {
            fs::create_dir_all(rt.join(dir)).unwrap();
            // like the real runtime: DXVK ships no 64-bit dxgi
            let names: &[&str] = match dir {
                "DXVK/x64" => &["d3d10core.dll", "d3d11.dll"],
                "DXVK/x32" => &["d3d10core.dll", "d3d11.dll", "dxgi.dll"],
                d if d.starts_with("DXMT") => &DXMT_DLLS,
                _ => &WINE_DLLS,
            };
            for n in names {
                fs::write(rt.join(dir).join(n), format!("{tag}:{n}")).unwrap();
            }
        }
        fs::create_dir_all(rt.join("Wine/lib/wine/x86_64-unix")).unwrap();
        let e = env::create(&d, "main", "rt").unwrap();
        for s in ["system32", "syswow64"] {
            fs::create_dir_all(e.prefix().join("drive_c/windows").join(s)).unwrap();
        }
        (t, d, e)
    }

    fn sys(e: &Env, dir: &str, name: &str) -> String {
        fs::read_to_string(e.prefix().join("drive_c/windows").join(dir).join(name)).unwrap()
    }

    /// A folder shaped like Apple's toolkit (`redist/lib`), unsigned.
    fn toolkit(t: &Path) -> PathBuf {
        let lib = t.join("gptk/redist/lib");
        let fw = lib.join("external/D3DMetal.framework");
        if !fw.exists() {
            fs::create_dir_all(fw.join("Versions/A")).unwrap();
            fs::write(fw.join("Versions/A/D3DMetal"), "framework").unwrap();
            std::os::unix::fs::symlink("Versions/A/D3DMetal", fw.join("D3DMetal")).unwrap();
            fs::write(lib.join("external/libd3dshared.dylib"), "shared").unwrap();
            fs::create_dir_all(lib.join("wine/x86_64-windows")).unwrap();
            for n in D3DMETAL_DLLS {
                fs::write(
                    lib.join("wine/x86_64-windows").join(n),
                    format!("apple:{n}"),
                )
                .unwrap();
            }
        }
        t.join("gptk")
    }

    #[test]
    fn dxmt_and_back() {
        let (_t, d, e) = setup();
        assert_eq!(get(&e), Renderer::Wine);
        set(&d, &e, Renderer::Dxmt).unwrap();
        assert_eq!(get(&e), Renderer::Dxmt);
        assert_eq!(sys(&e, "system32", "d3d11.dll"), "dxmt64:d3d11.dll");
        assert_eq!(sys(&e, "syswow64", "dxgi.dll"), "dxmt32:dxgi.dll");
        assert_eq!(sys(&e, "system32", "d3d12.dll"), "wine64:d3d12.dll");
        assert!(settings(&d, &e).is_empty());
        let reg = registry(&d, &e);
        assert!(reg.contains("\\Wine\\DllOverrides]\n\"d3d10core\"=\"native,builtin\"\n"));
        assert!(reg.contains("\"winemetal\"=\"builtin\"\n"));
        assert!(reg.contains("\"d3d12\"=-\n"));

        set(&d, &e, Renderer::Wine).unwrap();
        assert_eq!(sys(&e, "system32", "d3d11.dll"), "wine64:d3d11.dll");
        assert_eq!(sys(&e, "syswow64", "dxgi.dll"), "wine32:dxgi.dll");
        assert_eq!(settings(&d, &e), vec![("WINED3DMETAL", "0".to_string())]);
        // every override of the former renderer is taken back
        let reg = registry(&d, &e);
        for name in ["dxgi", "d3d10core", "d3d11", "d3d12", "winemetal"] {
            assert!(reg.contains(&format!("\"{name}\"=-\n")), "{name}");
        }
    }

    /// Steam's window is a Chromium browser and stays black on every renderer but DXVK, so
    /// Steam's own programs get DXVK whatever the environment uses for games.
    #[test]
    fn steam_programs_get_dxvk() {
        let (_t, d, e) = setup();
        let steam = e.prefix().join(STEAM_DIR);
        fs::create_dir_all(steam.join("bin/cef/cef.win64")).unwrap();
        set(&d, &e, Renderer::Dxmt).unwrap();
        let read = |p: PathBuf| fs::read_to_string(p).unwrap();
        assert_eq!(read(steam.join("d3d11.dll")), "dxvk64:d3d11.dll");
        assert_eq!(
            read(steam.join("bin/cef/cef.win64/d3d10core.dll")),
            "dxvk64:d3d10core.dll"
        );
        // a folder Steam did not create is not created
        assert!(!steam.join("bin/cef/cef.win7x64").exists());
        // games keep the renderer of the environment
        assert_eq!(sys(&e, "system32", "d3d11.dll"), "dxmt64:d3d11.dll");

        let reg = read(e.prefix().join(REG_FILE));
        assert_eq!(reg, registry(&d, &e));
        for program in STEAM_PROGRAMS {
            assert!(reg.contains(&format!(
                "\\AppDefaults\\{program}\\DllOverrides]\n\"d3d10core\"=\"native,builtin\"\n\"d3d11\"=\"native,builtin\"\n\"dxgi\"=\"builtin\"\n"
            )));
        }
        let calls = read(e.prefix().join("calls.txt"));
        // the fake wine's `echo` turns `\t` and `\r` of the path into control characters
        assert!(calls.lines().last().unwrap().starts_with("regedit /S C:"));
    }

    #[test]
    fn dxvk_and_back() {
        let (_t, d, e) = setup();
        set(&d, &e, Renderer::Dxvk).unwrap();
        assert_eq!(get(&e), Renderer::Dxvk);
        assert_eq!(sys(&e, "system32", "d3d11.dll"), "dxvk64:d3d11.dll");
        assert_eq!(sys(&e, "system32", "d3d10core.dll"), "dxvk64:d3d10core.dll");
        // no 64-bit dxgi in the payload: Wine's own stays
        assert_eq!(sys(&e, "system32", "dxgi.dll"), "wine64:dxgi.dll");
        assert_eq!(sys(&e, "syswow64", "dxgi.dll"), "dxvk32:dxgi.dll");
        assert_eq!(sys(&e, "system32", "winemetal.dll"), "wine64:winemetal.dll");
        assert!(settings(&d, &e).is_empty());
        assert!(registry(&d, &e).contains("\"d3d11\"=\"native,builtin\"\n\"d3d12\"=-\n"));

        // coming from DXMT, nothing of DXMT may stay behind
        set(&d, &e, Renderer::Dxmt).unwrap();
        set(&d, &e, Renderer::Dxvk).unwrap();
        assert_eq!(sys(&e, "system32", "dxgi.dll"), "wine64:dxgi.dll");
        assert_eq!(sys(&e, "system32", "winemetal.dll"), "wine64:winemetal.dll");

        set(&d, &e, Renderer::Wine).unwrap();
        assert_eq!(sys(&e, "system32", "d3d11.dll"), "wine64:d3d11.dll");

        fs::remove_file(d.runtimes().join("rt/DXVK/x64/d3d11.dll")).unwrap();
        assert!(set(&d, &e, Renderer::Dxvk).is_err());
        assert_eq!(get(&e), Renderer::Wine);
    }

    /// Nothing is written through a symlink that leads out of the data folder.
    #[test]
    fn apply_refuses_links_that_lead_outside() {
        let (t, d, e) = setup();
        let outside = t.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        let foreign = outside.join("d3d11.dll");
        fs::write(&foreign, "foreign").unwrap();
        let untouched = || {
            assert_eq!(fs::read_to_string(&foreign).unwrap(), "foreign");
            assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
        };
        let link = |to: &Path, at: &Path| std::os::unix::fs::symlink(to, at).unwrap();

        // a file next to Steam's programs
        let steam = e.prefix().join(STEAM_DIR);
        fs::create_dir_all(&steam).unwrap();
        link(&foreign, &steam.join("d3d11.dll"));
        assert!(apply(&d, &e).is_err());
        untouched();

        // Steam's folder itself
        fs::remove_dir_all(&steam).unwrap();
        link(&outside, &steam);
        assert!(apply(&d, &e).is_err());
        untouched();
        fs::remove_file(&steam).unwrap();

        // the folder of the registry file
        let torkel = e.prefix().join("drive_c/torkel");
        let _ = fs::remove_dir_all(&torkel);
        link(&outside, &torkel);
        assert!(apply(&d, &e).is_err());
        untouched();
        fs::remove_file(&torkel).unwrap();
        apply(&d, &e).unwrap();
    }

    #[test]
    fn dxmt_refused_when_payload_is_wine_builtin() {
        let (_t, d, e) = setup();
        let mut dll = vec![0u8; 0x40];
        dll.extend_from_slice(b"Wine builtin DLL");
        fs::write(d.runtimes().join("rt/DXMT/x64/d3d11.dll"), dll).unwrap();
        assert!(set(&d, &e, Renderer::Dxmt).is_err());
        assert_eq!(get(&e), Renderer::Wine);
    }

    #[test]
    fn d3dmetal_needs_import() {
        let (t, d, e) = setup();
        let kit = toolkit(t.path());
        assert!(set(&d, &e, Renderer::D3dMetal).is_err());
        assert!(import_d3dmetal(&d, "rt", t.path(), false).is_err());
        assert!(import_d3dmetal(&d, "../rt", &kit, false).is_err());
        // an unsigned toolkit is refused and changes nothing
        assert!(import_d3dmetal(&d, "rt", &kit, true).is_err());
        assert!(!d3dmetal_imported(&d, "rt"));

        import_d3dmetal(&d, "rt", &kit, false).unwrap();
        import_d3dmetal(&d, "rt", &kit, false).unwrap();
        let lib = d.runtimes().join("rt/Wine/lib");
        let pe = lib.join("wine/x86_64-windows");
        let read = |p: PathBuf| fs::read_to_string(p).unwrap();
        assert_eq!(read(pe.join("d3d12.dll")), "apple:d3d12.dll");
        assert_eq!(read(pe.join("d3d12.dll.wine-original")), "wine64:d3d12.dll");
        let link = lib.join("wine/x86_64-unix/d3d12.so");
        assert_eq!(fs::read_link(&link).unwrap(), Path::new(D3DMETAL_LINK));
        assert_eq!(read(link), "shared");
        let inner = lib.join("external/D3DMetal.framework/D3DMetal");
        assert!(inner.is_symlink());
        assert!(d.guard(&inner).is_ok());

        set(&d, &e, Renderer::D3dMetal).unwrap();
        assert_eq!(sys(&e, "system32", "d3d12.dll"), "apple:d3d12.dll");
        let vars = settings(&d, &e);
        assert!(registry(&d, &e).contains("\"d3d11\"=-\n"));
        assert_eq!(vars[0].0, "CX_APPLEGPTK_LIBD3DSHARED_PATH");
        assert!(
            vars[0]
                .1
                .ends_with("rt/Wine/lib/external/libd3dshared.dylib")
        );
        assert_eq!(
            vars[1],
            ("CX_ACTIVE_GRAPHICS_BACKEND", "d3dmetal".to_string())
        );

        set(&d, &e, Renderer::Dxmt).unwrap();
        // DXMT has no Direct3D 12: Apple's is switched off, not picked up half-way
        assert!(registry(&d, &e).contains("\"d3d12\"=\"\"\n"));
    }
}
