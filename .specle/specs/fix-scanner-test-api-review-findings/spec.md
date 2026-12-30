# Fix scanner-test-api review findings

## Bug description

A second independent review of `restrict-scanner-test-api` found 3 implementation-only defects
introduced by the fixes made in response to the first review round. All 3 are confined to code
this same change already wrote; the change's requirements and design remain valid and unaffected.

### Defect 1 (P3) — `resolve_start_point` lost its production caller again

**Expected behaviour:** `resolve_start_point` (the public method on `ScannerTask`) is reachable
from production code, per task 3.1 of `restrict-scanner-test-api`, which deliberately wired
`scan_commits_with_query` to call it so its existing test suite would count as real behavioural
coverage rather than implementation-only testing.

**Actual behaviour:** the review-1-f4 fix (extracting `resolve_start_point_on_repo` to avoid an
extra repository reopen on the hot path) changed `scan_commits_with_query`'s non-HEAD branch to
call the new private helper directly instead of `self.resolve_start_point(...)`. As a side effect,
`resolve_start_point` now has zero production callers — confirmed via
`grep -rn "\.resolve_start_point(" src/ --include="*.rs" | grep -v /tests/`, which returns nothing.
This is exactly the anti-pattern `restrict-scanner-test-api` exists to eliminate, reintroduced by
its own remediation.

**Root cause:** the extraction in review-1-f4 solved the performance problem (extra repo open) but
didn't preserve the separate, already-correct property that `resolve_start_point` itself has a real
caller. The fix only checked "is the extra open gone", not "does the public wrapper still get
called".

**Fix approach:** have `scan_commits_with_query`'s hot path call `self.resolve_start_point(start_ref)`
again (restoring task 3.1's wiring), and have `resolve_start_point` internally use the already-open
repository handle when one is available, rather than always opening its own — i.e. give
`resolve_start_point` an optional/internal fast path that reuses an existing handle, while its
existing 20+ test callers (which have no handle) keep working via its own open. Concretely: keep
`resolve_start_point_on_repo` as the shared peel-and-resolve logic, but route the hot path back
through `self.resolve_start_point(start_ref)`, and have `resolve_start_point` take the already-open
`self.repository()` handle instead of opening a second one via `spawn_blocking` — removing the
redundant open at its source, not by bypassing the public method.

### Defect 2 (P5, nit) — redundant round-trip in the hot path

**Expected/actual:** the review-1-f4 fix's hot-path call resolves a commit, converts it to a
`String` via `.id().to_string()`, then the caller re-parses that string back into a `gix::ObjectId`
and does a second `repo.find_commit(...)` lookup to get back to essentially the same commit object
it just had. Cheap compared to the eliminated repository open, but avoidable.

**Fix approach:** once defect 1's fix restores `resolve_start_point` as the real caller and
`resolve_start_point` uses the caller's open repository handle directly, the design should return
the resolved commit (or its id) without a `String` round-trip for the hot path specifically, or add
a one-line comment at the round-trip noting the tradeoff if removing it isn't practical without
over-complicating `resolve_start_point`'s public signature (used by 20+ test call sites with no
handle in scope).

### Defect 3 (P4) — hardcoded scanner id in new regression test

**Expected behaviour:** the new regression test
`src/scanner/task/tests/incremental_publish.rs::test_scan_commits_and_publish_incrementally_reaches_real_queue`
(added for `restrict-scanner-test-api`'s review-1-f1 fix) filters messages on the real global queue
by `producer_id`, so it needs a producer id that cannot collide with any other test's id.

**Actual behaviour:** `create_test_scanner_task` (`src/scanner/task/tests/helpers.rs:95`) hardcodes
the scanner/producer id as the literal `"test-scanner-123"` for every caller. No other test using
this helper currently also publishes to the real global queue, so the collision is dormant, but
nothing prevents a future test from doing so and silently polluting this test's message filter.

**Fix approach:** give `test_scan_commits_and_publish_incrementally_reaches_real_queue` its own
unique scanner/producer id (not the shared helper's hardcoded literal) when constructing its
scanner task, rather than changing the shared helper's default (which 12+ other call sites rely on
and which is safe for every caller that doesn't touch the real global queue).

## Regression-test evidence to establish

- A new or adapted test confirming `resolve_start_point` is called from `scan_commits_with_query`'s
  non-HEAD path again (e.g. re-verify `test_scan_from_annotated_tag_peels_to_commit` still passes
  through the restored wiring, and add a caller-reachability check if one doesn't already exist).
- `test_scan_commits_and_publish_incrementally_reaches_real_queue` updated to use its own producer
  id; confirm it still passes and still exercises the real `publish_message` path.
- Full quality gate suite re-run clean after both fixes: `cargo check --all-targets --all-features`,
  `cargo nextest run`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`.

## Relationship

Linked for concurrent delivery with the parent change `restrict-scanner-test-api` (currently
selected, `triaged`), per explicit user decision: these defects exist entirely within code that
change already introduced, and should ship together with it.
