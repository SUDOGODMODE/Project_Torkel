# Security

Torkel downloads and unpacks software and runs Windows programs on your Mac. This page states what it promises, how it keeps those promises, and how to report a problem.

## Reporting a vulnerability

Please do not open a public issue. Use GitHub's private reporting: on the repository page choose **Security → Report a vulnerability**. Describe what you did, what happened, and what you expected.

Torkel is a hobby project without a guaranteed response time. Reports are read and answered as soon as possible.

## What Torkel promises

1. **Your native Steam is never touched.** Torkel refuses a data folder that is, contains or lies inside `/Applications/Steam.app` or `~/Library/Application Support/Steam`.
2. **Torkel writes only inside its data folder** (`~/Library/Application Support/Torkel/`). Every path it writes or deletes passes one check (`DataDir::guard` in `crates/torkel/src/paths.rs`), with symlinks resolved.
3. **Torkel never sees your passwords.** You sign in to Steam in Steam's own window. Torkel has no login code and stores no credentials.
4. **Torkel never downloads or ships Apple's D3DMetal.** You import it from your own copy of Apple's Game Porting Toolkit; Torkel checks Apple's code signature first.
5. **Torkel does not bypass anti-cheat or copy protection.**

## How downloads are protected

- Runtimes are installed only if their SHA-256 checksum matches the one GitHub publishes for the release file. A release without a checksum is refused unless you pass `--allow-unverified`.
- A download larger than announced is aborted.
- Archives are unpacked into a temporary folder and moved into place only when everything succeeded. Entries that would leave the target folder (`..`, absolute paths, symlinks or hardlinks pointing outside, writes through a symlink) are rejected.
- All downloads use HTTPS; server error pages are never treated as files.

## How Windows programs are fenced in

A new environment is cut off from the Mac: Wine's drive `Z:` (the whole disk) and the links from the Windows user folders to your real Desktop, Documents and Downloads are removed. Wine is told not to create launchers in your home folder.

This is separation, not a sandbox. A Windows program runs with your user's rights, like any other program you start. Only run software you trust.

## Known limits

- Valve publishes no checksum for the Steam installer. Torkel fetches it over HTTPS from Valve's server and checks only that it is a Windows program.
- The runtime is built by a third party. The checksum proves the file is the one published, not that its content is harmless.
- The native-Steam check relies on the `HOME` environment variable.
- Torkel is not yet signed or notarized by Apple (planned for the release increment).

## For contributors

Every push runs the tests, the linter and a check of all dependencies against the RustSec advisory database. Security-relevant changes need a test that fails without the protection.
