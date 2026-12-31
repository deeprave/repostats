# Design

## Overview

Resolve the `#[allow(dead_code)]` items in the scanner/checkout-manager surface that `audit-allow-dead-code` deliberately deferred here: 14 originally identified items (an earlier overview draft miscounted this as 15; the classification below has always enumerated only 14), plus `CheckoutManager::create` (a 15th zero-caller item discovered during build and brought into scope with explicit user confirmation; see tasks.md task 6.2), for 15 items in total. The controlling principle for this change: tests must cover *behaviour*, not *implementation*. A method is legitimately retained only if a real production code path reaches it; a test calling the method directly, with no production caller, is not behavioural coverage — it is implementation testing with a `pub` modifier, and is evidence the method is unreachable, not evidence it should be kept.

Checking every item's actual production callers (not just whether any caller, test or otherwise, exists) against this principle produces a different split than an earlier pass of this design assumed:

1. **Genuinely dead, no callers anywhere** (6 items): remove outright.
2. **Dead to production, kept alive only by a test calling the method directly** (7 items): each has a production-code sibling that already does the equivalent job through a different, wired path. Remove the method and its direct-call tests; the sibling's own coverage (existing or to be confirmed) is the real behavioural coverage for that capability.
3. **Dead to production, but duplicates logic production actually runs inline** (1 item: `resolve_start_point`): the fix is not removal — it is deduplication. Refactor the production caller (`scan_commits_with_query`) to call the standalone method instead of re-implementing the same logic inline. This turns an already-substantial, genuinely valuable test suite into real coverage of the production path, rather than coverage of a dead duplicate.
4. **Test-only, mis-scoped** (1 item): compiled into production builds but only ever used by test code; should be `#[cfg(test)]`-gated like its sibling `new_with_repository`, not removed.

An earlier design pass classified group 2 and group 3's items together as "live behaviour, wrongly marked," reasoning that a test caller made the item non-dead. That reasoning is rejected here: none of those methods have a production caller, so a direct test call does not establish behavioural value — it only explains why the lint was silenced. Each item in groups 2 and 3 is re-justified below on its own evidence.

## Classification

### Remove outright (no callers anywhere, including tests)

| Item | File | Why |
| --- | --- | --- |
| `extract_repository_data` | `src/scanner/task/git_ops.rs:148` | No caller in src/ or tests/. |
| `ScannerTask::new_with_repository` | `src/scanner/task/core.rs:167` | Already `#[cfg(test)]`; zero callers even in test code. |
| `ScannerTask::is_remote` | `src/scanner/task/core.rs:229` | No caller anywhere. `is_remote_path` is used internally instead. The `is_remote` field and `is_remote_path` helper are retained (not removed) as deliberate groundwork for imminent remote-repository scanning support; only the accessor method is removed. |
| `CheckoutManager::render_default` | `src/scanner/checkout/manager.rs:175` | No caller anywhere. `render(Self::DEFAULT_TEMPLATE)` is called directly where needed. |
| `handle_queue_started_event` | `src/scanner/task/events.rs:85` | No caller anywhere, including tests. |
| `CheckoutManager::create` | `src/scanner/checkout/manager.rs` | No caller anywhere, including tests; discovered as a 15th zero-caller item during build task 6.2. |

### Remove — dead to production, superseded by a wired sibling (7 items)

Each row names the sibling that production actually calls, confirming the flagged method is a redundant, never-exercised alternative rather than a wiring gap. The test(s) that call the method directly are removed with it; where the sibling's own behaviour is not already covered by an existing test exercising the real production path, that gap is noted for a coverage check in tasks.

| Item | File | Production sibling actually used | Evidence |
| --- | --- | --- | --- |
| `publish_messages` (chunked/batched) | `queue_ops.rs:52` | `publish_message` (singular) — the only publish call in `scan_commits_with_query` (`git_ops.rs:185`). | No production caller of the plural form; no production need for the chunking/backpressure behaviour it implements. |
| `cleanup_checkout` (single-id) | `checkout/manager.rs:313` | `cleanup_all` — called from `scanner/manager.rs:710,850,944` and from `CheckoutManager`'s own `Drop`-equivalent path at `checkout/manager.rs:371`. | Production never cleans up a single checkout by id; it always clears all. |
| `is_checkout_active` | `checkout/manager.rs:347` | No production decision point reads checkout-active state at all. | `git_ops.rs:1344` uses the checkout manager directly without querying activity; zero production callers. |
| `subscribe_to_queue_events` | `events.rs:66` | `create_notification_subscriber` — called from `scanner/manager.rs:595`. | Production subscribes via the sibling method exclusively. |
| `handle_shutdown_event` | `events.rs:115` | None — `manager.rs` drives scanner shutdown directly, not through an event listener. | No production caller; the event-driven shutdown pattern this implements is not how shutdown actually happens. |
| `resolve_revision` | `git_ops.rs:1577` | `extract_commit_files_to_directory`'s own inline `rev_parse` + `find_commit` block (`git_ops.rs:1409-1426`). | A third parallel reimplementation of ref-to-SHA resolution (see also `resolve_start_point` below); its own doc comment says it was "moved from `CheckoutManager` to `ScannerTask`" as a leftover, and its one test is small and narrowly scoped. |
| `read_current_file_content` | `git_ops.rs:559` | Checkout-to-disk path at `git_ops.rs:1342+`, gated by `requirements().requires_file_content()` and wired in `scanner/manager.rs:483,505`. | The `FILE_CONTENT` requirement is real and wired, but production satisfies it by checking the file out to disk, not by reading the blob into a `String`. This method is an unused alternative strategy for the same requirement. |

### Deduplicate instead of removing (1 item: genuine behaviour, duplicated implementation)

| Item | File | Change |
| --- | --- | --- |
| `resolve_start_point` | `git_ops.rs:526` | `scan_commits_with_query` (`git_ops.rs:257-301`) inlines the identical ref-resolution and tag-peeling logic instead of calling this method. Refactor `scan_commits_with_query` to call `self.resolve_start_point(start_ref)`, removing the inline duplicate. This is the one case where the existing test suite (`tests/scanner/repository.rs`, `src/scanner/task/tests/git_reference_resolution.rs`, `diff_analysis.rs`, `sha256_repository.rs`) represents real, substantial behavioural value — once the method is wired into the actual scan path, those tests cover production behaviour instead of a dead duplicate. |

### Narrow scope instead of removing (test-only, currently mis-scoped)

| Item | File | Change |
| --- | --- | --- |
| `TemplateVars::with_all_fields` | `checkout/manager.rs:80` | Used only by `manager.rs`'s own `#[cfg(test)]` block. Add `#[cfg(test)]` alongside removing `#[allow(dead_code)]` — it should not compile into production builds. |

## Behavioural risk and mitigation

Removing `resolve_revision`, `read_current_file_content`, `cleanup_checkout`, `is_checkout_active`, `subscribe_to_queue_events`, `handle_shutdown_event`, and `publish_messages` removes real, working code, not stubs. Each is superseded by a sibling that already runs in production, so no capability is lost — but the superseding sibling's own behaviour must already be covered by a genuine behavioural test (one that exercises it through the real production path: `ScannerTask::scan_commits_with_query`/`scan_commits_and_publish_incrementally`, `CheckoutManager::prepare_checkout_directory`/`cleanup_all`, `create_notification_subscriber`, the checkout-to-disk extraction path). Tasks must confirm this for each sibling before deleting the superseded method's tests, and add a behavioural test for the sibling first if a gap is found, per the stated principle: uncovered-by-behaviour code is removed, not left untested.

## Capability impact

- **MODIFIED**: `scanner-test-api-boundary` (new capability from this spec) — once delivered, defines the resolved boundary: 6 removed outright (no callers), 7 removed as dead duplicates of a wired sibling (with their direct-call tests removed and sibling coverage confirmed or added), 1 deduplicated into its production caller (test suite retained, now covering the real path), 1 re-scoped to `#[cfg(test)]`.
- No change to any other existing capability record. `dead-code-audit`'s own capability record is not modified — this change fulfils the deferred decision it recorded, it does not alter that record's own requirements.

## Error handling

No error-handling changes to any retained/deduplicated method's `ScanResult`/`CheckoutResult` error paths. Removing a superseded method removes its error paths entirely, which is already covered by removing its own tests.

## Test strategy

- For the 7 "remove — superseded" items: before deleting each method and its direct-call tests, confirm the production sibling already has at least one test exercising it through the real pipeline entry point. If not, add one first (behavioural, through the public scan/checkout/event entry point, not a direct internal call) so the capability stays covered.
- For `resolve_start_point`: refactor `scan_commits_with_query` to call it; run the existing reference-resolution test suite unchanged afterward to confirm it still passes against the now-real production path.
- For the 6 removed-outright items: no test callers exist; nothing to adapt.
- Add `#[cfg(test)]` to `with_all_fields`; confirm its two existing in-module tests still compile and pass.
- Full quality gate after each change:
  - `cargo check --all-targets --all-features`
  - `cargo clippy --all-targets --all-features -- -D warnings`
  - `cargo nextest run`
  - `cargo fmt --check`
