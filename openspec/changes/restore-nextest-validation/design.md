## Context

`cargo nextest run` now works in the active repository, but the configured validation path does not reflect that recovery. Local pre-commit still runs only formatting and `cargo check`, while PR validation runs a matrix build check that allows warnings and does not execute `nextest` or strict `clippy`.

This leaves three different validation stories in play:

- local developer hooks
- PR workflow checks
- the stricter command set the project now expects in practice

The design goal is to align those paths without broadening the change into dependency updates or unrelated test cleanup work.

## Goals / Non-Goals

**Goals:**
- re-enable `cargo nextest` in local pre-commit validation
- re-enable strict `cargo clippy` in local pre-commit validation
- add matching `nextest` and strict `clippy` steps to PR validation
- make the expected Rust validation path explicit and consistent

**Non-Goals:**
- changing subsystem behavior or test design beyond what is needed to run the validation commands
- updating dependencies unless a concrete validation blocker requires it
- redesigning the entire CI matrix or introducing new reporting systems

## Decisions

### Decision: Treat validation alignment as configuration work first

The primary implementation should update validation configuration rather than assume new code fixes are required.

Rationale:
- `cargo nextest run` already works in the current repo state
- the main gap is disabled hooks and missing PR steps, not a known broken test suite
- this keeps the change tightly scoped to the proposal’s actual remaining need

Alternatives considered:
- reopening broad test-fixup work
  - rejected because there is no current evidence that nextest restoration itself is still blocked

### Decision: Enforce the same core commands locally and in PR validation

The aligned command set should be:

- `cargo check --all-targets --all-features`
- `cargo nextest run`
- `cargo clippy --all-targets --all-features -- -D warnings`

Rationale:
- these commands reflect the current intended Rust validation standard
- they balance fast structural checking, full test execution, and strict lint enforcement
- they match the project’s explicit guidance added to `checks/rust.md`

Alternatives considered:
- keep `cargo check --bins --tests` in CI as the primary gate
  - rejected because it is weaker than the current desired validation standard

### Decision: Remove warning-tolerant validation for the main PR path

The PR workflow should not rely on `RUSTFLAGS="-A warnings"` in the main validation path once strict `clippy` is present.

Rationale:
- warning-tolerant checks undermine the purpose of strict lint alignment
- the project’s done criteria require resolving warnings, not tolerating them

## Risks / Trade-offs

- [Cross-platform CI exposes environment-specific failures] → Keep the matrix, but add the stricter commands explicitly so failures are visible and actionable.
- [Pre-commit becomes slower] → Accept the added cost because it matches the intended quality gate and catches problems earlier.
- [Nextest behavior diverges by platform] → Validate in PR CI as well as locally so differences are detected before merge.
