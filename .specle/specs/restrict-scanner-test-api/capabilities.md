## Added

### scanner-test-api-boundary

Source: `requirements.md` and `design.md` in this spec.

New capability record for `.specle/capability/scanner-test-api-boundary.md`, with these requirements and scenarios:

#### Requirement: Scanner and checkout-manager test/helper surface is audited structurally
The project SHALL audit the scanner and checkout-manager test/helper API surface as a structural whole, not as isolated methods reviewed independently.

- Scenario: Audit covers the full test-support surface — every one of the 14 originally flagged items (an earlier design draft miscounted this as 15), plus `CheckoutManager::create` (a 15th zero-caller item discovered during build), is traced to its actual production callers (not merely any caller, test included), establishing which are genuinely reachable from the real scan/checkout/event pipeline and which are not.

#### Requirement: Integration tests depending on non-public access are identified and refactored
Tests that depend on implementation rather than observable behaviour — calling a method directly with no production caller reaching it — SHALL be identified. Where the method duplicates logic a production path already runs inline, the duplication is removed by wiring the production path to the method, turning the existing test into real behavioural coverage. Where the method is a genuinely unused alternative to a sibling the production path already uses, the method and its direct-call tests are removed rather than kept or rewritten, since there is no behaviour left to refactor a test toward.

- Scenario: A duplicated-logic method is wired into its production caller — `resolve_start_point` duplicates the ref-resolution/tag-peeling logic `scan_commits_with_query` ran inline; `scan_commits_with_query` is refactored to call `resolve_start_point`, after which its existing test suite (`src/scanner/task/tests/git_reference_resolution.rs`, `diff_analysis.rs`, `sha256_repository.rs`) covers the real production path instead of a dead duplicate. (`tests/scanner/repository.rs`, cited when this scenario was first written, was later found to be an orphaned, never-compiled test tree and removed entirely during this change's build.)
- Scenario: A direct-call test on an unreachable method is removed, not rewritten — `publish_messages`, `cleanup_checkout`, `is_checkout_active`, `subscribe_to_queue_events`, `handle_shutdown_event`, `resolve_revision`, and `read_current_file_content` each have no production caller and a wired sibling (`publish_message`, `cleanup_all`, [no production reader of checkout-active state], `create_notification_subscriber`, [no production shutdown listener], the inline resolution in `extract_commit_files_to_directory`, and the checkout-to-disk `FILE_CONTENT` path respectively) that already does the job; their direct-call tests are removed along with the methods.

#### Requirement: Unjustified dead code and shortcut helpers are removed
Dead code, hidden shortcuts, and implementation-coupled helper entry points SHALL be removed where they are no longer justified by a concrete, reviewable need.

- Scenario: An unjustified helper with zero callers anywhere is removed — `extract_repository_data`, `ScannerTask::new_with_repository`, `ScannerTask::is_remote`, `CheckoutManager::render_default`, `handle_queue_started_event`, and `CheckoutManager::create` are removed (zero callers anywhere, including tests). The `is_remote` field and `is_remote_path` helper underlying the removed `is_remote` method are retained, not removed, as deliberate groundwork for imminent remote-repository scanning support; this is documented at their definition rather than treated as dead code.
- Scenario: An unjustified helper kept alive only by a test calling it directly is removed — `publish_messages`, `cleanup_checkout`, `is_checkout_active`, `subscribe_to_queue_events`, `handle_shutdown_event`, `resolve_revision`, and `read_current_file_content` are removed, each superseded in production by a named sibling (see `design.md`'s classification table), with their direct-call tests removed and the sibling's existing behavioural coverage confirmed.

#### Requirement: Remaining non-public API use is justified case by case
Any remaining non-public API use that cannot reasonably be replaced SHALL be examined case by case and kept only with an explicit, reviewable justification.

- Scenario: A retained item is justified by genuine production reachability, not by a test caller alone — `resolve_start_point` is retained and un-flagged only after `scan_commits_with_query` is refactored to actually call it, making it reachable from the real scan pipeline. `TemplateVars::with_all_fields` is re-scoped to `#[cfg(test)]` rather than removed, since its only callers are themselves in-module tests and it has no production role to lose.

No other current capability record is affected. `dead-code-audit` is not modified: this spec fulfils the deferred decision that record's own delivery recorded, without changing `dead-code-audit`'s own requirements or scenarios.
