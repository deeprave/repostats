# Tasks

## 1. Dependency upgrade

- [x] 1.1 Bump `gix` to the current release (0.91, or later if newer by implementation time) with features `["blocking-network-client", "sha256"]` in `Cargo.toml`, and verify with `cargo tree -p gix` that the resolved version matches.
- [x] 1.2 Align `gix-object`, `gix-protocol`, `gix-transport`, and `gix-url` direct requirements in `Cargo.toml` to the versions the chosen `gix` release depends on (do not pick them independently), and verify with `cargo tree -i gix-date` that only one `gix-date` version remains in the resolved graph.
- [x] 1.3 Remove any duplicated `gix*` entries from `[dev-dependencies]` that are already covered by `[dependencies]`, and verify with `cargo check --all-targets --all-features` that nothing regresses. (No duplicated `gix*` dev-dependencies existed; also bumped `reqwest` 0.12 -> 0.13 to converge the duplicate reqwest/hyper/rustls stack pulled in by the new `gix-transport`.)
- [x] 1.4 Run `cargo update`, then `cargo audit`, and verify RUSTSEC-2025-0140 (`gix-date`) no longer appears in the report. (0 vulnerabilities; only the 4 pre-accepted unmaintained-crate warnings remain.)

## 2. Fix compiler and lint fallout from the version jump

- [x] 2.1 Run `cargo check --all-targets --all-features` and work through the resulting compiler errors from the `gix` 0.81 -> current API changes, verifying with a clean `cargo check` when done. (Single error: `Repository::is_shallow()` now returns `Result<bool, Error>`; fixed in `src/scanner/types.rs` with `.ok()`, consistent with the field's existing `Option<bool>` semantics.)
- [x] 2.2 Run `cargo clippy --all-targets --all-features -- -D warnings` and fix any new lint fallout, verifying with a clean run. (No new lint fallout.)
- [x] 2.3 Run `cargo nextest run` and fix any test failures caused by the API changes (excluding the hex-truncation issues tracked separately in Task Group 3), verifying with a fully passing suite. (589/589 passed, no changes needed.)

## 3. Fix fixed-length hex object ID assumptions

- [x] 3.1 In `src/scanner/task/git_ops.rs`, replace the `to_hex_with_len(40).to_string()` / `gix::ObjectId::from_hex(...)` round-trip at the reference-resolution site (~line 546) with passing the `ObjectId` directly or using `to_hex()`, and verify with a unit test that resolving a SHA-256 ref returns the full 64-character hex id. (`resolve_start_point` now uses `to_hex()`; full SHA-256-length verification lands with the fixtures in Task Group 4.)
- [x] 3.2 In `src/scanner/task/git_ops.rs`, fix the equivalent round-trip at the commit-diff site (~lines 753, 768), and verify diff analysis still passes for an existing SHA-1 fixture. (`get_commit_diff_files` now carries the `ObjectId` itself across the `spawn_blocking` boundary via `commit.id().detach()`, instead of a truncated string round-trip; also fixed a non-round-tripping truncated log message at the old line 849.)
- [x] 3.3 In `src/scanner/task/git_ops.rs`, fix the remaining `to_hex_with_len(40)` call sites used to build `CommitInfo.hash` / `parent_hashes` (~lines 856, 1332, 1342) to use the object's full hex length, and verify with `assert_eq!(hash.len(), id.kind().len_in_hex())` style assertions instead of a hardcoded `40`. (`CommitInfo.hash` and `.parent_hashes` now use `to_hex()`; `short_hash` intentionally keeps `to_hex_with_len(8)` for display.)
- [x] 3.4 Update the hardcoded `40`-length assertions in `src/scanner/task/tests/file_extraction.rs` (lines 283, 287), `src/scanner/tests/manager.rs` (lines 596, 607, 633), and `tests/scanner/repository.rs` (lines 165, 176, 202) to compare against the object's actual hex length rather than a literal `40`, and verify each test still passes against the existing SHA-1 fixtures. (All three now derive `expected_hex_len` from `repo.object_hash().len_in_hex()` instead of a literal `40`; 589/589 tests still pass.)
- [x] 3.5 Audit `src/scanner/task/tests/diff_analysis.rs`'s `gix::ObjectId::from_hex(...).unwrap()` call sites to confirm they parse full-length hex produced by test helpers (not truncated), and verify by running the diff-analysis test module. (Confirmed: both sites parse either the now-fixed `resolve_start_point` output or real `git rev-parse` CLI output, neither of which truncates.)

## 4. SHA-256 fixtures and tests

- [x] 4.1 Add a SHA-256 repository fixture helper (parallel to the existing SHA-1 fixture helper in `src/scanner/task/tests/helpers.rs`, using `git init --object-format=sha256`), and verify it builds a usable repository by opening it with `gix` in a smoke test. (`init_test_git_repo_sha256` and `create_test_repository_sha256` added; `test_open_sha256_repository` confirms `repo.object_hash() == gix::hash::Kind::Sha256` with 64-char ids.)
- [x] 4.2 Add a commit-traversal test against the SHA-256 fixture (parallel to the existing SHA-1 traversal tests), and verify it enumerates commits correctly with full 64-character hashes. (`test_commit_traversal_sha256` in new module `src/scanner/task/tests/sha256_repository.rs`.)
- [x] 4.3 Add a diff-analysis test against the SHA-256 fixture, and verify changed files and change types match the SHA-1-equivalent scenario. (`test_diff_analysis_sha256`.)
- [x] 4.4 Add a file-content-extraction test against the SHA-256 fixture, and verify extracted content matches the expected file content. (`test_file_content_extraction_sha256`; also added `test_short_sha_resolution_sha256` and a fixture sanity check `test_fixture_produces_sha256_ids`.)
- [x] 4.5 Add a test exercising `src/plugin/builtin/dump/format.rs`'s short-hash display against a SHA-256 commit hash, and verify the 8-character prefix is a valid prefix of the full 64-character hash. (`test_compact_format_short_hash_for_sha256_commit`, added to that file's existing `tests` module.)

## 5. Toolchain and final validation

- [x] 5.1 Check the `rust-version` (MSRV) of the `gix` release chosen in Task 1.1 against `rust-toolchain.toml`'s current `1.100.1` pin, and bump the toolchain only if the MSRV requires it; verify with `rustc --version` against the pin. (`gix` 0.91's MSRV is 1.95, below the existing 1.100.1 pin; no toolchain change needed.)
- [x] 5.2 Run the full validation set (`cargo check --all-targets --all-features`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `cargo nextest run`) and verify all pass with both SHA-1 and SHA-256 fixtures in the suite. (All clean; `cargo fmt` needed one pass to reformat the new SHA-256 test files; full suite is 596/596.)
- [x] 5.3 Run `cargo audit` once more and verify only the previously-accepted unmaintained-crate warnings (`chrono`, `chrono-tz`, `unsafe-libyaml`) remain, with no open vulnerabilities. (0 vulnerabilities; 4 pre-accepted unmaintained-crate warnings: `chrono`, `chrono-tz`, `chrono-tz-build`, `unsafe-libyaml`.)

## 6. PR review follow-up (post-implementation)

- [x] 6.1 Fix a Windows CI failure in `test_scanner_task_initialization` unrelated to SHA-256: `std::fs::canonicalize()` returns the `\\?\` verbatim-path prefix on Windows, which the test's path-normalization check didn't expect. Switched the three `.canonicalize()` call sites in `src/scanner/manager.rs` to `dunce::canonicalize()` (added as a direct dependency; already present transitively), which resolves paths without the prefix when legal.
- [x] 6.2 Add a manager-level test (`test_validate_repository_discovers_sha256_repository`) exercising the production `ScannerManager::validate_repository` -> `gix::discover` path (not just `gix::open`) against a SHA-256 fixture, including discovery from a nested working directory, per independent review finding that the SHA-256 tests only exercised `gix::open`.
- [x] 6.3 Strengthen `test_diff_analysis_sha256` to exercise the second commit's parent-diff path and assert `CommitInfo.parent_hashes` is the full 64-character SHA-256 id of the initial commit, per independent review finding that the test only required root-commit (parent-less) changes.
- [x] 6.4 Stop silently discarding the error from `Repository::is_shallow()` in `src/scanner/types.rs`'s `RepositoryDataBuilder`; now logs a warning via `log::warn!` before falling back to the existing `Option<bool>` / default-`false` behavior, per independent review finding that a shallow-detection failure was reported identically to "not shallow" with no diagnostic.
- [x] 6.5 Bump our direct `sha2` dependency 0.10 -> 0.11 to converge with the version `gix-hash` already pulls in transitively, eliminating the duplicate `sha2`/`digest`/`generic-array`/`crypto-common`/`block-buffer` dependency stacks (per independent review's withdrawn-but-valid dependency-bloat observation). Fixed the one resulting API break (`digest 0.11`'s `finalize()` no longer returns a `LowerHex`-implementing type) in `src/scanner/manager.rs`'s scanner-ID hashing by hex-encoding the byte slice directly. Verified byte-for-byte correctness against an independently computed `shasum -a 256` value for a known input (via a temporary test, removed after verification), not just that it compiles.

## Workflow follow-up (resolved)

- The 5 Dependabot alerts on `gix`/`gix-transport` were confirmed closed once this change's dependency graph reached `main`.
- The open Dependabot PRs for `gix-protocol`, `gix-object`, `gix-url`, and `reqwest` were confirmed superseded and closed; the `dirs` 6.0→7.0 PR (unrelated to this change) was rebased and merged separately.
- This change is archived here as part of the OpenSpec-to-Specle conversion.
