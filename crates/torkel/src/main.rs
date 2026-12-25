use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use torkel::{env, paths::DataDir, perf, renderer, runtime, steam, system};

#[derive(Parser)]
#[command(
    name = "torkel",
    version,
    about = "Manage Wine runtimes for Windows Steam on macOS"
)]
struct Cli {
    /// Machine-readable JSON output
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Check prerequisites (Apple Silicon, macOS, Rosetta 2, free space)
    Check,
    /// Manage Wine runtimes
    Runtime {
        #[command(subcommand)]
        cmd: RuntimeCmd,
    },
    /// Manage Windows environments
    Env {
        #[command(subcommand)]
        cmd: EnvCmd,
    },
    /// Windows Steam inside an environment
    Steam {
        #[command(subcommand)]
        cmd: SteamCmd,
    },
}

#[derive(Subcommand)]
enum EnvCmd {
    /// List environments
    List,
    /// Create an environment that uses an installed runtime
    Create {
        name: String,
        #[arg(long)]
        runtime: String,
    },
    /// Stop and delete an environment with everything installed in it
    Remove { name: String },
    /// Show or choose what translates Direct3D: wine, dxmt or dxvk (D3D 10/11), d3dmetal (D3D 11/12)
    Renderer {
        name: String,
        renderer: Option<String>,
    },
    /// Check that no drive letter or user folder of the environment leads out of Torkel's data folder (read-only)
    Check { name: String },
    /// Record processor, memory and GPU use of the running Wine programs into the environment's perf.csv
    Perf {
        name: String,
        /// Seconds between two samples
        #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..))]
        interval: u64,
        /// Stop after this many samples; without it, record until no Wine program runs any more
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        samples: Option<u32>,
    },
}

#[derive(Subcommand)]
enum SteamCmd {
    /// Download Valve's installer and install Steam into the environment
    Install { env: String },
    /// Start Steam in the background
    Start {
        env: String,
        /// Extra arguments passed to steam.exe (after `--`)
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// Stop Steam and every other program of the environment
    Stop { env: String },
}

#[derive(Subcommand)]
enum RuntimeCmd {
    /// List available and installed runtimes
    List,
    /// Download, verify and install a runtime version
    Install {
        version: String,
        /// Install even if the release has no checksum
        #[arg(long)]
        allow_unverified: bool,
    },
    /// Remove an installed runtime
    Remove { name: String },
    /// Import Apple's D3DMetal from your own Game Porting Toolkit into a runtime
    D3dmetal {
        runtime: String,
        /// The mounted toolkit disk image, or its `redist` or `redist/lib` folder
        path: PathBuf,
        /// Do not verify Apple's code signature
        #[arg(long)]
        skip_signature_check: bool,
    },
}

fn print_json(v: &serde_json::Value) {
    println!("{}", serde_json::to_string(v).expect("json"));
}

/// JSON as is, otherwise one `key: value` line per field (or per list entry).
fn print_result(cli: &Cli, v: &serde_json::Value) {
    if cli.json {
        return print_json(v);
    }
    let line = |o: &serde_json::Value| {
        let fields: Vec<String> = o
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, v)| format!("{k}: {}", v.as_str().map_or(v.to_string(), String::from)))
            .collect();
        println!("{}", fields.join(", "));
    };
    match v.as_array() {
        Some(list) => list.iter().for_each(line),
        None => line(v),
    }
}

async fn run(cli: &Cli) -> Result<bool> {
    let data = DataDir::resolve()?;
    // one changing command at a time; `check` and the lists only read
    let read_only = matches!(
        &cli.cmd,
        Cmd::Check
            | Cmd::Runtime {
                cmd: RuntimeCmd::List
            }
            | Cmd::Env { cmd: EnvCmd::List }
            | Cmd::Env {
                cmd: EnvCmd::Renderer { renderer: None, .. }
            }
            // a recording runs as long as the game and must not block `steam stop`
            | Cmd::Env {
                cmd: EnvCmd::Check { .. } | EnvCmd::Perf { .. }
            }
    );
    let _lock = if read_only { None } else { Some(data.lock()?) };
    match &cli.cmd {
        Cmd::Check => {
            let r = system::check(&data);
            if cli.json {
                print_json(&serde_json::to_value(&r)?);
            } else {
                println!("Apple Silicon: {}", r.apple_silicon);
                println!("macOS: {}", r.macos_version.as_deref().unwrap_or("unknown"));
                println!("Rosetta 2: {}", r.rosetta);
                match r.free_bytes {
                    Some(b) => println!("Free space: {} GB", b / 1_000_000_000),
                    None => println!("Free space: unknown"),
                }
                if !r.rosetta {
                    println!(
                        "Install Rosetta 2 with: softwareupdate --install-rosetta --agree-to-license"
                    );
                }
            }
            Ok(r.ok)
        }
        Cmd::Runtime { cmd } => {
            let tool = runtime::sources()
                .into_iter()
                .next()
                .context("no runtime source")?;
            match cmd {
                RuntimeCmd::List => {
                    let available = runtime::list_available(&tool).await?;
                    let installed = runtime::list_installed(&data).await?;
                    if cli.json {
                        print_json(
                            &serde_json::json!({ "available": available, "installed": installed }),
                        );
                    } else {
                        println!("Available:");
                        for a in &available {
                            let v = if a.verified {
                                "verified"
                            } else {
                                "no checksum"
                            };
                            println!("  {} ({} MB, {v})", a.version, a.size / 1_000_000);
                        }
                        println!("Installed:");
                        for i in &installed {
                            println!("  {}", i.name);
                        }
                    }
                }
                RuntimeCmd::Install {
                    version,
                    allow_unverified,
                } => {
                    let i = runtime::install(&data, &tool, version, *allow_unverified).await?;
                    if cli.json {
                        print_json(&serde_json::to_value(&i)?);
                    } else {
                        println!("Installed {} at {}", i.name, i.path.display());
                    }
                }
                RuntimeCmd::D3dmetal {
                    runtime,
                    path,
                    skip_signature_check,
                } => {
                    renderer::import_d3dmetal(&data, runtime, path, !skip_signature_check)?;
                    print_result(
                        cli,
                        &serde_json::json!({ "d3dmetal": "imported", "runtime": runtime }),
                    );
                }
                RuntimeCmd::Remove { name } => {
                    runtime::remove(&data, name).await?;
                    if cli.json {
                        print_json(&serde_json::json!({ "removed": name }));
                    } else {
                        println!("Removed {name}");
                    }
                }
            }
            Ok(true)
        }
        Cmd::Env { cmd } => {
            let out = match cmd {
                EnvCmd::List => serde_json::to_value(env::list(&data)?)?,
                EnvCmd::Create { name, runtime } => {
                    serde_json::to_value(env::create(&data, name, runtime)?)?
                }
                EnvCmd::Remove { name } => {
                    env::remove(&data, name)?;
                    serde_json::json!({ "removed": name })
                }
                EnvCmd::Renderer { name, renderer: r } => {
                    let e = env::get(&data, name)?;
                    if let Some(r) = r {
                        renderer::set(&data, &e, renderer::Renderer::parse(r)?)?;
                    }
                    serde_json::json!({ "env": name, "renderer": renderer::get(&e).name() })
                }
                EnvCmd::Check { name } => {
                    let report = env::check(&data, &env::get(&data, name)?)?;
                    print_result(cli, &serde_json::to_value(&report)?);
                    return Ok(report.ok);
                }
                EnvCmd::Perf {
                    name,
                    interval,
                    samples,
                } => {
                    let e = env::get(&data, name)?;
                    let every = std::time::Duration::from_secs(*interval);
                    serde_json::to_value(perf::record(&data, &e, every, *samples)?)?
                }
            };
            print_result(cli, &out);
            Ok(true)
        }
        Cmd::Steam { cmd } => {
            let out = match cmd {
                SteamCmd::Install { env: name } => {
                    let e = env::get(&data, name)?;
                    steam::install(&data, &e, steam::INSTALLER_URL).await?;
                    serde_json::json!({ "installed": name })
                }
                SteamCmd::Start { env: name, args } => {
                    let e = env::get(&data, name)?;
                    let pid = steam::start(&data, &e, args)?;
                    serde_json::json!({ "started": name, "pid": pid, "log": e.path.join("wine.log") })
                }
                SteamCmd::Stop { env: name } => {
                    steam::stop(&data, &env::get(&data, name)?)?;
                    serde_json::json!({ "stopped": name })
                }
            };
            print_result(cli, &out);
            Ok(true)
        }
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let code = match run(&cli).await {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(e) => {
            let msg = format!("{e:#}");
            eprintln!("error: {msg}");
            if cli.json {
                print_json(&serde_json::json!({ "error": msg }));
            }
            1
        }
    };
    std::process::exit(code);
}
