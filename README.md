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
2. **A graphics translator** turns the game's DirectX calls into Metal, Apple's graphics API (D3DMetal for DirectX 11/12, DXMT for DirectX 10/11).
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

## Roadmap

| Increment | Goal |
|---|---|
| I0 | Proof of feasibility: Steam starts in Wine, a game runs for 30 minutes, native Steam is unaffected |
| I1 | One click to Steam: set up the environment, install and start Windows Steam |
| I2 | Full build management: list, install, update, remove versions |
| I3 | Renderer choice, logs, clearer error messages |
| I4 | Signed and notarized release |

Out of scope for version 1: stores other than Steam, online features that require anti-cheat, ARM64 runtimes, a built-in game library.

## Documentation

Project documents live in [`docs/`](docs/). They are currently written in German and will be translated to English.

| Document | Content |
|---|---|
| [01 Project management](docs/01-projektmanagement.md) | Mandate, phases, risks, decision log, open items |
| [02 Requirements](docs/02-loesungsanforderungen.md) | Goals, use cases, functional and quality requirements |
| [03 System architecture](docs/03-systemarchitektur.md) | Context, building blocks, runtime views, architecture decisions |
| [04 Test concept](docs/04-testkonzept.md) | Test levels, test cases, acceptance |
| [05 Spec Kit and implementation plan](docs/05-speckit-und-umsetzungsplan.md) | Development workflow, increments |
| [06 Spec drafts](docs/06-specs-entwurf.md) | Constitution and feature specifications |
| [07 Gap analysis](docs/07-lueckenanalyse.md) | Known gaps and unverified statements |
| [08 Research results](docs/08-rechercheergebnisse.md) | Findings with sources |
| [09 Technology evaluation](docs/09-technik-evaluation.md) | Comparison of four technical approaches |

## License

Torkel will be released under the **GNU General Public License v3.0**.

Third-party components keep their own licenses: Wine (LGPL-2.1-or-later), DXMT, DXVK, MoltenVK. Apple's Game Porting Toolkit is subject to Apple's license and is not distributed by this project.

## Disclaimer

Torkel is an independent open-source project. It is not affiliated with, sponsored by or endorsed by Valve, Apple or CodeWeavers. Steam is a trademark of Valve Corporation. All other trademarks belong to their respective owners.
