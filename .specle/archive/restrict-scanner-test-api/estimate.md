# Estimate

## T-shirt size: M

## Breakdown

- **New files**: ~0. This is a boundary/cleanup change, not new functionality; no new production modules are expected.
- **Modified files**: ~8–10.
  - `src/scanner/task/core.rs`, `src/scanner/task/git_ops.rs`, `src/scanner/task/queue_ops.rs`, `src/scanner/task/events.rs`, `src/scanner/checkout/manager.rs` — 15 `#[allow(dead_code)]` production `pub` methods to individually classify (`remove now` / `keep with justification` / `needs decision`).
  - Scanner-side integration tests that currently call these methods, concentrated in `tests/scanner/tasks.rs`, `tests/scanner/messaging.rs`, `tests/scanner/repository.rs`, plus in-module `src/scanner/task/tests/` and `src/scanner/checkout/tests/` directories — several of these are expected to need rewriting to go through a genuinely public entry point, or removal if no such point exists and the behaviour isn't otherwise covered.
- **Estimated tasks**: ~15–20 top-level.
- **Key risks**:
  - This is case-by-case judgement work, not a mechanical sweep: of the 15 flagged items, at least 6 (`extract_repository_data`, `new_with_repository`, `is_remote`, `with_all_fields`, `render_default`, `handle_queue_started_event`) have zero callers anywhere outside their own defining file and are strong `remove now` candidates; the remaining ~9 are called only from test code, which is exactly the "shortcut vs. legitimate behaviour-oriented test" distinction the spec asks to resolve, and needs per-method judgement.
  - Removing a method that integration tests rely on requires either finding (or creating) a genuine public substitute, or accepting the test loses coverage of that path — a design-relevant decision, not just mechanical deletion.
  - `src/scanner/checkout/manager.rs`'s `CheckoutManager` is used across several test files; changes there have a wider blast radius than the `task/` module changes.
  - Must preserve the green `cargo clippy --all-targets --all-features -- -D warnings` / `cargo test` baseline throughout, same constraint `audit-allow-dead-code` worked under.

## Confidence: Medium

The inventory of flagged items and their call sites is concrete (verified directly against the current source), but the actual disposition of each ambiguous "called only from tests" item requires judgement during design/implementation that can't be fully predicted from static analysis alone.

## Recommendation

Size M, warranting a design stage before `tasks`. A short design pass should fix the classification of each of the 15 items up front (explicit `remove now` / `keep` / `needs decision` list, as `audit-allow-dead-code` did), decide the pattern for refactored tests (what "a reasonably available public API" means case by case), and flag anything that turns out to need a `needs decision` escalation of its own rather than being resolved inside this change — consistent with this spec's own "examined case by case" requirement. No reason to split the work into multiple changes; the scope is already narrowly bounded to the scanner/checkout-manager surface `audit-allow-dead-code` deliberately deferred here.

## Similar past work

- `.specle/archive/audit-allow-dead-code/` — the direct predecessor. Same classification methodology (inventory → classify → remove/keep/decide → reverify), same green-baseline constraint, and the explicit source of this change's scope (it isolated exactly this scanner/checkout-manager surface as "temporary, explicit exceptions pending the follow-up boundary cleanup"). That change ran 5 task groups across a much broader subsystem set (`core`, `notifications`, `plugin`, `queue`, `scanner`); this one is narrower in subsystem but adds the test-refactoring dimension that one didn't need.
