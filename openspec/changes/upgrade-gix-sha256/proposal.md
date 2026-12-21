# Proposal

## Why

`repostats` depends on `gix` 0.81, which only reads and writes SHA-1 object IDs. Repositories created with `git init --object-format=sha256`, or with newer Git defaults, cannot be scanned at all. Separately, the pinned `gix-object`, `gix-protocol`, and `gix-transport` requirements hold back a transitively pulled `gix-date 0.10.7`, which carries an open security advisory (RUSTSEC-2025-0140) and is also the subject of 5 open GitHub Dependabot alerts naming `gix`/`gix-transport` (submodule path traversal and command injection, plus an HTTP credential-leak-on-redirect issue). Both problems share the same fix: upgrading to a current `gix` release with its sub-crates aligned. Doing this now, deliberately, closes the security alerts and unlocks SHA-256 support in one coordinated pass instead of two separate dependency churns.

## What Changes

- Bump `gix` from 0.81 to the current release (0.91, or later if a newer one has shipped by implementation time), with the `sha256` feature enabled.
- Align `gix-object`, `gix-protocol`, `gix-transport`, and `gix-url` direct version requirements to the versions the chosen `gix` release depends on, removing the version skew that currently holds an old `gix-date` in the resolved graph.
- Fix the code that assumes a fixed 40-character (SHA-1) hex object ID, in both scanner git operations and plugin output formatting, so SHA-256 (64-character) object IDs round-trip and display correctly.
- Add SHA-256 repository fixtures and tests alongside the existing SHA-1 ones, covering commit traversal, diff analysis, and file extraction.
- Bump the Rust toolchain if the target `gix` release's MSRV requires it (current pin is 1.100.1; `gix` 0.91's MSRV is below that, so this is not expected to be a blocker).
- **BREAKING**: `gix::ObjectId` grows in size when the `sha256` feature is enabled; any code that assumes a fixed-size SHA-1 `ObjectId` (rather than treating it as opaque) needs review.

## Capabilities

### New Capabilities
- `sha256-repository-support`: Define the scanner's ability to discover, open, and scan repositories that use the SHA-256 object format, alongside the existing SHA-1 support.

### Modified Capabilities
- None. `thread-safe-gix-boundary` constrains a prior refactor to not require replacing the `gix` crate family; a version upgrade within the same crate family does not change that spec's requirements, so no delta is needed there.

## Impact

- Affected code: `Cargo.toml` (`gix`, `gix-object`, `gix-protocol`, `gix-transport`, `gix-url` requirements), `src/scanner/task/git_ops.rs` (hex ID construction and parsing), `src/plugin/builtin/dump/format.rs` (short-hash display slicing), scanner test helpers and fixtures (`src/scanner/task/tests/`, `src/scanner/tests/manager.rs`, `tests/scanner/repository.rs`), and `rust-toolchain.toml` if the MSRV requires it.
- Affected systems: dependency resolution and the security advisories tied to it (closes RUSTSEC-2025-0140 and the 5 open Dependabot alerts on `gix`/`gix-transport`), the scanner's git object handling, and plugin output formatting of commit hashes.
