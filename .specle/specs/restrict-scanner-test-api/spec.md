# Restrict scanner test API surface

## Problem

The scanner subsystem and its checkout manager still expose test and helper entry points that appear to shortcut implementation details rather than exercise observable behaviour. Some integration tests depend on this internal structure, which keeps dead-code allowances alive and weakens the scanner's intended public boundary. The dead-code audit (`audit-allow-dead-code`) isolated the remaining allowances to this scanner/checkout-manager test-support surface, so the project needs to decide deliberately whether those entry points belong in the supported API, should be removed or hidden from non-test builds, or replaced with behaviour-oriented coverage.

## Outcome

- The scanner and checkout-manager test/helper API surface is audited structurally, not as isolated methods.
- Integration tests that currently rely on non-public or shortcut access paths are identified and refactored to use public APIs and observable behaviour instead.
- Dead code, hidden shortcuts, and implementation-coupled helper entry points are removed where no longer justified.
- Any remaining non-public API use is examined case by case, keeping only cases that cannot reasonably be replaced, each with explicit justification.

## Boundaries

- Affected code: `src/scanner/task/*`, `src/scanner/checkout/manager.rs`, scanner-related tests in `src/scanner/tests/`, `src/scanner/task/tests/`, `src/scanner/checkout/tests/`, and `tests/`.
- Affected systems: scanner public API surface, checkout-manager helper surface, integration test design, and remaining dead-code cleanup in the scanner subsystem.
- Related: follows on from the now-delivered `dead-code-audit` capability, which identified this surface as the remaining allowance set needing a deliberate decision.

## Capability

- New: `scanner-test-api-boundary` — the boundary between scanner production APIs, test-only helpers, and behaviour-oriented integration tests.
