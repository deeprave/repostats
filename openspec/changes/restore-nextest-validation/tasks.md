## 1. Local Validation Alignment

- [x] 1.1 Re-enable the `cargo clippy` pre-commit hook with strict warning enforcement.
- [x] 1.2 Re-enable the `cargo nextest run` pre-commit hook.
- [x] 1.3 Confirm the local hook command set matches the intended Rust validation guidance.

## 2. PR Workflow Alignment

- [x] 2.1 Add an explicit `cargo clippy --all-targets --all-features -- -D warnings` step to the PR workflow.
- [x] 2.2 Add an explicit `cargo nextest run` step to the PR workflow.
- [x] 2.3 Remove warning-tolerant configuration from the main PR validation path where it weakens the intended quality gate.

## 3. Verification

- [x] 3.1 Run `cargo check --all-targets --all-features`.
- [x] 3.2 Run `cargo nextest run`.
- [x] 3.3 Run `cargo clippy --all-targets --all-features -- -D warnings`.
- [x] 3.4 Confirm local and PR validation definitions are aligned with the implemented command set.
