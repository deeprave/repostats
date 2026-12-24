# Upgrade gix to 0.91 with SHA-256 repository support

## Problem

`repostats` depended on `gix` 0.81, which only reads and writes SHA-1 object IDs — repositories created with `git init --object-format=sha256`, or with newer Git defaults, could not be scanned at all. Separately, the pinned `gix-object`/`gix-protocol`/`gix-transport` requirements held back a transitively pulled `gix-date 0.10.7`, carrying an open security advisory (RUSTSEC-2025-0140) and 5 open GitHub Dependabot alerts. Both problems shared the same fix: upgrading to a current `gix` release with its sub-crates aligned.

## Outcome

- Bumped `gix` 0.81 → 0.91 with the `sha256` feature enabled, aligning `gix-object`, `gix-protocol`, `gix-transport`, and `gix-url` to the versions that release depends on — converging the resolved graph onto a single current `gix-date` and closing RUSTSEC-2025-0140 and the 5 Dependabot alerts.
- Fixed every fixed-40-character hex object ID assumption in `src/scanner/task/git_ops.rs` and the scanner test suite, replacing truncate-and-reparse round-trips with passing `ObjectId` directly or calling `to_hex()` for the full length.
- Added SHA-256 repository fixtures and tests alongside the existing SHA-1 ones, covering repository discovery (including via `gix::discover` from a nested working directory), commit traversal, diff analysis (including parent-hash assertions), file extraction, and short-hash display formatting.
- Confirmed `gix` 0.91's MSRV (1.95) stays under the existing `rust-toolchain.toml` pin (1.100.1); no toolchain change needed.
- Post-review follow-up, from an independent review of the implementation PR:
  - Fixed a pre-existing, unrelated Windows CI failure: `std::fs::canonicalize()` returns the `\\?\` verbatim-path prefix on Windows; switched three call sites in `src/scanner/manager.rs` to `dunce::canonicalize()`.
  - Added a manager-level test exercising `ScannerManager::validate_repository`'s `gix::discover` path (not just `gix::open`) against a SHA-256 fixture.
  - Strengthened the diff-analysis test to assert `CommitInfo.parent_hashes` is the full 64-character SHA-256 id of the initial commit, not just that some change set is non-empty.
  - Stopped silently discarding `Repository::is_shallow()`'s error in `RepositoryDataBuilder`; it now logs a warning before falling back to the existing default.
  - Converged the project's direct `sha2` dependency 0.10 → 0.11 to match the version `gix-hash` already pulled in transitively, eliminating a duplicate `sha2`/`digest`/`generic-array`/`crypto-common`/`block-buffer` dependency stack. Fixed the one resulting API break (`digest 0.11`'s `finalize()` no longer returns a `LowerHex`-implementing type) by hex-encoding the byte slice directly, and verified byte-for-byte correctness against an independently computed `shasum -a 256` value for a known input (not just that it compiled).

Delivered and merged to `main` via PR #71.

## Boundaries

- Affected code: `Cargo.toml` (`gix`/`gix-object`/`gix-protocol`/`gix-transport`/`gix-url`/`sha2` requirements), `src/scanner/task/git_ops.rs`, `src/plugin/builtin/dump/format.rs`, `src/scanner/manager.rs`, `src/scanner/types.rs`, scanner test helpers and fixtures.
- Non-goals: fetching from a SHA-256 remote over the network; migrating `serde_yaml` or the unmaintained-crate warnings; re-architecting how `ScannerTask`/`ScannerManager` store repository handles (the `thread-safe-gix-boundary` pattern stays as-is, since a version bump within the `gix` family does not conflict with it).

## Capability

- New: `sha256-repository-support` — the scanner's ability to discover, open, and scan repositories that use the SHA-256 object format, alongside the existing SHA-1 support.
