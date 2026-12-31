## 1. Defect 1 (P3) — restore `resolve_start_point` as a real production caller

- [x] 1.1 Confirmed `self.resolve_start_point(` is no longer called from `scan_commits_with_query` (only `resolve_start_point_on_repo` directly); `test_scan_from_annotated_tag_peels_to_commit` already exercises `scan_commits_with_query`'s non-HEAD annotated-tag path, giving immediate regression coverage once the wiring is restored.
- [x] 1.2 Restored `scan_commits_with_query`'s non-HEAD branch to call `self.resolve_start_point(start_ref).await` instead of `resolve_start_point_on_repo(&repo, start_ref)` directly.
- [x] 1.3 Changed `resolve_start_point` to use `self.repository()` (the cheap thread-local handle, same pattern `scan_commits_with_query` itself already uses for synchronous git operations) instead of opening a second repository via `spawn_blocking` + `open_repository_with_context`. Since `self.repository()` is a thread-local clone, not a filesystem open, `resolve_start_point` no longer needs `spawn_blocking` at all — it now does the resolve-and-peel synchronously via `resolve_start_point_on_repo`. Its 20+ existing test callers still call it with no handle of their own in scope and are unaffected, since it keeps materializing its own handle internally.
- [x] 1.4 `cargo check --all-targets --all-features` clean; `cargo nextest run -E 'test(resolve_start_point) or test(git_reference_resolution) or test(annotated_tag)'` 4/4 passed; confirmed via grep that `self.resolve_start_point(` has a production call site again (`src/scanner/task/git_ops.rs:290`).

## 2. Defect 2 (P5) — avoid/document the redundant string round-trip

- [x] 2.1 The round-trip (`resolve_start_point` returns `String` → caller re-parses to `ObjectId` → `find_commit`) remains, since `resolve_start_point`'s public `String`-returning contract is relied on by its own 20+ test callers and can't be changed without a wider API break. Added a one-line comment at the call site noting why it remains.
- [x] 2.2 `cargo clippy --all-targets --all-features -- -D warnings` clean.

## 3. Defect 3 (P4) — give the new regression test its own producer id

- [x] 3.1 `test_scan_commits_and_publish_incrementally_reaches_real_queue` now constructs its scanner task directly via `create_test_repo` + `ScannerTask::builder_for_tests` with the unique id `"test-scanner-incremental-publish"`, instead of the shared `create_test_scanner_task` helper's hardcoded `"test-scanner-123"` literal. The shared helper itself is unchanged, so its other 12+ call sites are unaffected.
- [x] 3.2 `cargo nextest run -E 'test(incremental_publish)'` passes; still calls `scan_commits_and_publish_incrementally` and asserts real-queue message framing.

## 4. Final validation

- [x] 4.1 Full project quality gate suite re-run clean: `cargo check --all-targets --all-features` clean, `cargo nextest run` 595/595 passed (6 skipped), `cargo clippy --all-targets --all-features -- -D warnings` clean, `cargo fmt --check` clean, `cargo test --doc` 17/17 passed.
- [x] 4.2 Confirmed by grep: `src/scanner/task/git_ops.rs:290` is a non-test production call site for `resolve_start_point`.
