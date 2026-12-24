# validation-alignment

## Purpose

Defines the local and CI validation behavior required to keep pre-commit and PR checks aligned around `clippy` and `nextest`.

## ADDED Requirements

### Requirement: Local Rust validation SHALL include nextest and strict clippy
The project SHALL configure local pre-commit validation so Rust changes are checked with `cargo nextest` and `cargo clippy -- -D warnings` in addition to the existing baseline checks.

#### Scenario: Rust pre-commit hooks are enabled
- **WHEN** a developer or agent inspects the local pre-commit configuration
- **THEN** the configuration includes enabled Rust hooks for `cargo nextest run` and strict `cargo clippy`

### Requirement: Pull request validation SHALL enforce the same core Rust quality gates
The project SHALL configure PR validation to run `cargo nextest` and strict `cargo clippy` alongside compilation checks so CI enforces the same core Rust validation path expected locally.

#### Scenario: PR workflow includes nextest and clippy
- **WHEN** a contributor inspects the PR validation workflow
- **THEN** the workflow includes explicit steps for `cargo nextest run` and `cargo clippy --all-targets --all-features -- -D warnings`

### Requirement: Main validation paths SHALL not tolerate warnings silently
The main local and PR validation paths MUST NOT rely on warning-suppressing configuration that weakens the project's Rust quality gate.

#### Scenario: PR validation does not relax warnings
- **WHEN** a contributor inspects the main PR validation steps
- **THEN** the workflow does not use warning-suppressing flags as a substitute for strict lint enforcement
