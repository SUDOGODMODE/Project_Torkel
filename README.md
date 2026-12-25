# Torkel

**Run your Windows Steam library on Apple Silicon Macs — without a virtual machine.**

Torkel is a macOS app that manages the building blocks needed to play Windows games from Steam on a Mac: it downloads them, keeps them up to date and lets you switch versions. On top of that it sets up Windows Steam inside Wine and starts it with one button.

It is meant to be for the Mac what [ProtonUp-Qt](https://github.com/DavidoTek/ProtonUp-Qt) is for Linux.

> **Status: early development.** The project is in its initialization phase. Requirements, architecture and technology evaluation are done; there is no usable release yet. See [Roadmap](#roadmap).

## What Torkel will do

- **Manage runtimes** — list, install, update and remove prebuilt Wine runtimes (CrossOver-based builds).
- **Integrate D3DMetal** — use the Game Porting Toolkit file that *you* download from Apple. Torkel never downloads or ships it.
- **Set up Windows Steam** — create an isolated Windows environment and install the Windows Steam client into it.
- **Start and stop Steam** — one button each. You sign in yourself; Torkel never sees your credentials.

## How it works

Three pieces make a Windows Steam game start on a Mac:

1. **Wine** runs Windows programs directly on macOS. It is a compatibility layer, not a virtual machine.
2. **A graphics translator** turns the game's DirectX calls into Metal, Apple's graphics API (D3DMetal for DirectX 11/12, DXMT or DXVK for DirectX 10/11).
3. **Windows Steam** runs inside Wine and launches the game.

Torkel puts these pieces together and keeps them current, so you don't need a terminal.

## Principles

These are fixed rules of the project, not aspirations:

- **Your native Steam is off limits.** Torkel never writes to the macOS Steam app or its data folder. It only writes to its own data folder.
- **No virtual machine.** Games run through Wine directly on macOS.
- **No credentials.** Torkel never handles, stores or logs Steam or Apple logins.
- **License compliance.** D3DMetal is never part of this repository or of a release. You supply Apple's file yourself.
- **Fair play.** Anti-cheat systems are not circumvented to play online.
- **Simple.** One selection box, a few buttons.
- **Safe by default.** HTTPS downloads from fixed sources, checksum verification where the source provides one, no administrator rights, no telemetry.

## Architecture

- **Core in Rust** — version management, downloads, verification, environment setup and process control. The core is a standalone program that also works from the terminal. It builds on [`libprotonup`](https://github.com/auyer/Protonup-rs).
- **Window in Swift** — a native macOS interface that calls the core and exchanges JSON with it.

## Requirements

- Mac with Apple Silicon
- macOS — minimum version still to be defined; developed on macOS 27
- Rosetta 2 — today's Wine runtimes are x86_64 builds

Apple restricts Rosetta 2 starting with macOS 28. Torkel records the architecture of every build so that ARM64 runtimes can be added once they exist.

## Building from source

You need Rust (stable, edition 2024) and Apple's developer tools.

```sh
cargo build --release      # builds target/release/torkel
cargo test --workspace     # runs all tests, no network and no Wine needed
```

The command line tool is work in progress. Available so far:

```sh
torkel check                       # prerequisites: Apple Silicon, macOS, Rosetta 2, free space
torkel runtime list                # available and installed runtimes
torkel runtime install <version>   # download, verify SHA-256, install
torkel runtime remove <name>
torkel env create <name> --runtime <runtime>   # new Windows environment, cut off from the Mac's folders
torkel env list | remove <name>
torkel steam install <env>         # Valve's installer, run inside the environment
torkel steam start <env>           # start Steam in the background
torkel steam stop <env>
torkel env renderer <env> [wine|dxmt|dxvk|d3dmetal]   # what translates Direct3D for games
                                   # (Steam's own window always runs on DXVK)
torkel runtime d3dmetal <runtime> <path>         # import Apple's D3DMetal from your own Game Porting Toolkit
torkel env check <env>             # verify that no drive letter or user folder leads out of Torkel's data folder
torkel env perf <env>              # record processor, memory and GPU use while a game runs (perf.csv)
```

Add `--json` to any command for machine-readable output.

## Security

What Torkel promises, how downloads and environments are protected, the known limits and how to report a problem: see [SECURITY.md](SECURITY.md).

## Repository layout

| Path | Content |
|---|---|
| `crates/torkel/` | The core: library and the `torkel` command line tool |
| `crates/libprotonup/` | Modified copy of [`libprotonup`](https://github.com/auyer/Protonup-rs) (GPL-3.0); changes are listed in its `CHANGES.md` |
| `.github/` | Continuous integration and dependency updates |

## Roadmap

| Increment | Goal |
|---|---|
| I0 | Proof of feasibility: Steam starts in Wine, a game runs for 30 minutes, native Steam is unaffected |
| I1 | One click to Steam: set up the environment, install and start Windows Steam |
| I2 | Full build management: list, install, update, remove versions |
| I3 | Renderer choice, logs, clearer error messages |
| I4 | Signed and notarized release |

Out of scope for version 1: stores other than Steam, online features that require anti-cheat, ARM64 runtimes, a built-in game library.

## License

Torkel will be released under the **GNU General Public License v3.0**.

Third-party components keep their own licenses: Wine (LGPL-2.1-or-later), DXMT, DXVK, MoltenVK. Apple's Game Porting Toolkit is subject to Apple's license and is not distributed by this project.

## Disclaimer

Torkel is an independent open-source project. It is not affiliated with, sponsored by or endorsed by Valve, Apple or CodeWeavers. Steam is a trademark of Valve Corporation. All other trademarks belong to their respective owners.
