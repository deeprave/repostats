## Why

The project can now run `cargo nextest` successfully, but local and CI validation are still not aligned. Pre-commit still has `cargo nextest` and `cargo clippy` disabled, and the PR workflow does not yet enforce the same Rust quality gates we want for routine development.

## What Changes

- Re-enable the local `cargo nextest` pre-commit hook now that the suite is working.
- Re-enable the local `cargo clippy` pre-commit hook so local validation matches intended CI quality checks.
- Add explicit `cargo clippy` and `cargo nextest` steps to the PR workflow.
- Align the documented validation path around `cargo check`, `cargo nextest`, and strict `clippy`.
- Keep the change focused on validation configuration rather than dependency churn or unrelated test refactors unless a concrete failure blocks the validation path.

## Capabilities

### New Capabilities
- `validation-alignment`: Define the local and CI validation behavior required to keep pre-commit and PR checks aligned around `clippy` and `nextest`.

### Modified Capabilities
- None.

## Impact

- Affected code: `.pre-commit-config.yaml`, `.github/workflows/pr.yml`, and any validation-related project documentation.
- Affected systems: local developer workflow, PR validation, Rust linting, and test execution.
