# Audit allowed dead code after the facade/lint cleanup

## Problem

The `introduce-service-facades` lint cleanup used a number of targeted `#[allow(dead_code)]` annotations on APIs treated as compatibility surface, documented boundary, or future-facing helper surface. Left unaudited, these allowances risk hiding design drift and speculative or obsolete APIs surviving indefinitely, weakening the project's minimum-first public-surface and YAGNI-driven cleanup policy (see `ADR-0004`).

## Outcome

- Audited the `#[allow(dead_code)]` annotations added during the facade and lint-cleanup work.
- Classified each allowed item as still-justified compatibility/documented boundary, removable now, or needing an explicit architectural decision.
- Removed allowances and unused APIs where no longer justified.
- Kept only the smallest set of dead-code allowances that are intentionally supported and explicitly defensible: scanner/checkout-manager test-support helpers (deferred to the follow-up `restrict-scanner-test-api` work) and one narrowly-scoped `core::styles` allowance for generated enum variants.

## Boundaries

- Affected code: recently annotated items across `src/core/`, `src/notifications/`, `src/plugin/`, `src/queue/`, and `src/scanner/`.
- Governed by [ADR-0004](../../adr/ADR-0004-allow-dead-code-policy.md).
- Related: produced the follow-up change `restrict-scanner-test-api` for the remaining scanner/checkout-manager boundary decision.

## Capability

- New: `dead-code-audit` — the policy and cleanup work for reviewing intentionally allowed dead code after the facade/lint cleanup.
