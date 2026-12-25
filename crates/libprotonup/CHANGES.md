# Changes to libprotonup in this repository

This crate is a modified copy of `libprotonup` from
[auyer/Protonup-rs](https://github.com/auyer/Protonup-rs), commit `b0e03e4`
(version 1.0.0-rc4), licensed under GPL-3.0. The original copyright notices
are unchanged. Modifications made for Torkel, as required by section 5 of the
GPL-3.0:

- 2026-12-25: Copied `Cargo.toml`, `README.md` and `src/` into this
  workspace. Not copied: `src/github.rs` and `src/variants.rs` (not part of
  the upstream module tree).
- 2026-12-25: `hashing.rs`: the checksum read loop now reads until EOF
  instead of stopping at the first short read.
- 2026-12-25: `downloads.rs`: `Asset` reads GitHub's `digest` field;
  `Download` gains `digest_sha256` (lower-case hex), filled by
  `get_download_info` and `get_all_download_variants`.
- 2026-12-25: `downloads.rs`: `download_to_async_write`,
  `download_file_into_memory` and `list_releases` fail on non-success HTTP
  status.
- 2026-12-25: `downloads.rs`: `list_releases` requests `per_page=100`.
- 2026-12-25: `downloads.rs`: removed the `eprintln!` fallback warning from
  `get_download_info`.
- 2026-12-25: `files.rs`: `unpack_file` no longer uses `unwrap()`. It extracts
  into `.staging-<name>` and renames on success, removes the staging folder on
  error, and refuses an existing target or a non-plain name.
- 2026-12-25: `files.rs`: archive entries must consist of plain path
  components; absolute or escaping symlinks, writes through archive symlinks
  and unsupported entry types are rejected; hardlinks are remapped to the new
  top level and validated.
- 2026-12-25: Test-only: added `digest_sha256: None` to `Download` literals in
  existing tests (`files.rs`, `tool_variants.rs`).
- 2026-12-25 (after security review): `files.rs` — symlink targets may only
  climb with leading `..`; a `..` after a name is rejected, because that name
  can itself be a symlink to `.` (chained symlink escape). File entries whose
  name ends in `/` are rejected. A leading `./` folder entry is accepted.
  Tests `refuses_existing_target` and `list_releases_fails_on_403` strengthened
  so they fail without their protection.
