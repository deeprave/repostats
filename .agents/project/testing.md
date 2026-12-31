# Testing

## Frameworks

- `cargo nextest` for running the test suite (`cargo nextest run`).
- `cargo test` doctests remain part of the validated baseline alongside nextest.
- `tempfile` and `serial_test` as dev-dependencies supporting isolated, serialised test fixtures (notably for scanner/git-repository tests that need exclusive filesystem state).

## Organisation

- Unit tests live alongside their modules under `src/`, in `tests` submodules (e.g. `src/scanner/tests/`, `src/scanner/task/tests/`).
- Top-level integration tests live under `tests/` (e.g. `tests/scanner_integration.rs`).
- Scanner tests commonly build throwaway git fixture repositories (including both SHA-1 and SHA-256 object-format variants — see the `sha256-repository-support` capability record) rather than relying on checked-in fixture data.

## Quality gates

Enforced both locally (pre-commit) and in PR CI, across a matrix (ubuntu/macos/windows on stable, ubuntu/macos on beta as a forward-compatibility canary):

- `cargo check --all-targets --all-features`
- `cargo nextest run`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo fmt` (pre-commit only)

No formal code-coverage percentage threshold is established. `cargo audit` is used ad hoc (not in the enforced CI gate) to check for security advisories; dependency upgrades are expected to keep it clean of real vulnerabilities, tolerating a small set of already-reviewed "unmaintained crate" warnings (currently `chrono`, `chrono-tz`, `chrono-tz-build`, `unsafe-libyaml`).

## Pre-commit setup

`.pre-commit-config.yaml` uses the standard Rust-only pattern: generic file-hygiene hooks from `pre-commit-hooks` (whitespace, YAML/TOML/JSON/XML validity, merge-conflict markers, large files, no-commit-to-`main`), plus `local`/`language: system` hooks that shell out to the project's own pinned `cargo fmt`/`clippy`/`check`/`nextest` rather than using Python-based Rust tooling. This is the recommended pattern and is not expected to change; see `security.md` for a planned addition (secret scanning).
