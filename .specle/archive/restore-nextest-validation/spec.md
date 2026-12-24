# Restore and align nextest/clippy validation

## Problem

`cargo nextest` could run successfully again, but local and CI validation were not aligned: pre-commit still had `cargo nextest` and `cargo clippy` disabled, and the PR workflow did not enforce the same Rust quality gates expected for routine development.

## Outcome

- Re-enabled the local `cargo nextest` pre-commit hook.
- Re-enabled the local `cargo clippy` pre-commit hook.
- Added explicit `cargo clippy` and `cargo nextest` steps to the PR workflow.
- Aligned the documented validation path around `cargo check`, `cargo nextest`, and strict `clippy`.
- Removed warning-tolerant (`RUSTFLAGS="-A warnings"`) configuration from the main PR validation path.

## Boundaries

- Affected code: `.pre-commit-config.yaml`, `.github/workflows/pr.yml`, and validation-related project documentation.
- Non-goals: changing subsystem behavior or test design, updating dependencies unless a concrete validation blocker required it, redesigning the CI matrix.

## Capability

- New: `validation-alignment` — the local and CI validation behavior required to keep pre-commit and PR checks aligned around `clippy` and `nextest`.
