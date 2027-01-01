## 1. Establish baseline

- [x] 1.1 Run the full test suite and note passing state as the behavioural baseline (particularly `src/scanner/task/tests/requirements.rs` and any test constructing `ScanRequires` values). Baseline: 595 passed, 6 skipped, 0 failed (`cargo nextest run --workspace`).

## 2. Create the core module

- [x] 2.1 Add test(s) in `src/core/` asserting `ScanRequires` flag semantics (bit values, `union`/`intersection`/`difference`, dependency inclusion such as `FILE_CONTENT` implying `FILE_CHANGES` implying `COMMITS`) against the new module path, to drive its creation. 6 tests in `src/core/requirements.rs::tests`.
- [x] 2.2 Create `src/core/requirements.rs` containing the `ScanRequires` type, its constants (`NONE`, `COMMITS`, `FILE_CHANGES`, `FILE_CONTENT`, `HISTORY`, `SUPPRESS_PROGRESS`, `FILE_INFO`), and all existing impls (`from_bits`, `bits`, `is_empty`, `contains`, `union`, `intersection`, `difference`, `requires_*`, `suppresses_progress`, `Default`, `BitOr`, `BitOrAssign`, `BitAnd`, `BitAndAssign`, `Display`), moved verbatim from `src/scanner/types.rs`. Note: `BitAndAssign` and `Display` impls were also present on the original and are included (spec.md's impl list was incomplete; no behavioural change, just the full verbatim set).
- [x] 2.3 Register the new module in `src/core/mod.rs` (`pub mod requirements;`), matching the existing flat-module convention used by other `core/` submodules (no separate `core/api.rs` facade exists).

## 3. Remove the scanner-owned definition and re-export

- [x] 3.1 Delete the `ScanRequires` definition from `src/scanner/types.rs`.
- [x] 3.2 Remove `ScanRequires` from `src/scanner/api.rs`'s re-export list (`pub use crate::scanner::types::{ScanMessage, ScanRequires, ScanStats};` loses `ScanRequires`).
- [x] 3.3 Confirm `cargo check` now fails at every call site still importing `ScanRequires` via `crate::scanner::types` or `crate::scanner::api`, establishing the full list of sites needing repointing. 18 files identified (more than the original grep found — it missed several `scanner/task/tests/*` files and `scanner/tests/manager.rs` that import transitively or via glob/helpers): `src/app/cli/tests/display_tests.rs`, `src/plugin/api.rs`, `src/plugin/builtin/dump/mod.rs`, `src/plugin/builtin/output/mod.rs`, `src/plugin/manager.rs`, `src/plugin/traits.rs`, `src/plugin/types.rs`, `src/scanner/task/core.rs`, `src/scanner/task/tests/author_filtering.rs`, `src/scanner/task/tests/commit_traversal.rs`, `src/scanner/task/tests/diff_analysis.rs`, `src/scanner/task/tests/git_reference_resolution.rs`, `src/scanner/task/tests/helpers.rs`, `src/scanner/task/tests/incremental_publish.rs`, `src/scanner/task/tests/requirements.rs`, `src/scanner/task/tests/scan_statistics.rs`, `src/scanner/task/tests/sha256_repository.rs`, `src/scanner/tests/manager.rs`, `src/scanner/types.rs` (doc comment reference only).

## 4. Repoint every caller

- [x] 4.1 Repoint scanner-internal usage (`src/scanner/task/core.rs` and all `src/scanner/task/tests/*`, `src/scanner/tests/manager.rs`) to import `ScanRequires` from `crate::core::requirements`.
- [x] 4.2 Repoint plugin-side usage (`src/plugin/traits.rs`, `src/plugin/types.rs`, `src/plugin/manager.rs`, `src/plugin/api.rs`, `src/plugin/builtin/output/mod.rs`, `src/plugin/builtin/dump/mod.rs`) to import from `crate::core::requirements`.
- [x] 4.3 Repoint `src/app/cli/tests/display_tests.rs`'s import to `crate::core::requirements`.
- [x] 4.4 Confirm `cargo check`/`cargo build` is clean with no remaining `crate::scanner::types::ScanRequires` or `crate::scanner::api::ScanRequires` references anywhere in the workspace. Confirmed via `cargo check --workspace --all-targets` (clean, only pre-existing unused-dependency warnings) and `rg -n "scanner::types::ScanRequires|scanner::api::ScanRequires"` (zero matches). Also found and removed a duplicate `#[cfg(test)] mod tests` block in `src/scanner/types.rs` that tested `ScanRequires` directly (not caught by the original file-list grep, found via the compiler's own error list); its two uncovered assertions (bitwise `&` operator, two-part `Display` combination) were merged into `src/core/requirements.rs`'s test module so no coverage was lost.

## 5. Validation

- [x] 5.1 Run the full test suite (`cargo nextest run --workspace` or project-documented equivalent) and confirm it matches the Task 1 baseline exactly — no behavioural change expected. Result: 596 passed, 6 skipped, 0 failed (net +1 from baseline's 595: the duplicate `scanner::types` test module, 6 tests, was removed and merged/expanded into `core::requirements`'s test module, 8 tests — no coverage lost, one bitwise-`&`-operator case added).
- [x] 5.2 Run clippy/format quality gates and confirm clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean (only pre-existing unused-dependency manifest warnings). `cargo fmt --check`: found import-ordering diffs in 5 files from new `use` lines; ran `cargo fmt` to fix, then confirmed `cargo fmt --check` clean.
