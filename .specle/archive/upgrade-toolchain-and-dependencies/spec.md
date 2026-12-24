# Upgrade Rust toolchain and dependencies

## Problem

The merged `introduce-service-facades` work restored a clean local and CI baseline, but also exposed version skew between local development and CI (a `colored` crate version with a different enum shape under the PR matrix). The repository was carrying toolchain and dependency drift that needed correcting deliberately.

## Outcome

- Explicitly pinned the repository Rust baseline to `1.90.0` via `rust-toolchain.toml` (`profile = "minimal"`, requesting only `rustfmt` and `clippy`); the CI stable lane follows that pin instead of floating `stable`, with `beta` kept as a forward-compatibility canary.
- Upgraded `reqwest` 0.11 → 0.12, collapsing duplicate `reqwest`/`hyper`/`rustls` stacks to a single `0.12` family.
- Refreshed core runtime and test utility packages (`tokio`, `serde`, `serde_json`, `thiserror`, `log`, `once_cell`, `tempfile`, `serial_test`).
- Updated `.github/workflows/codeql.yaml` to `github/codeql-action@v4`; bumped `Cargo.toml` to directly target `reqwest 0.12`, `gix 0.74`, `gix-object 0.51`, `gix-protocol 0.52`, `gix-url 0.33.1` (later superseded by `upgrade-gix-sha256`'s further bump to `gix` 0.91).
- Kept `cargo test` and `cargo clippy --all-targets --all-features -- -D warnings` green throughout, validated per bounded slice.

This change also proposed a second capability, `dependency-refresh`, but no consolidated delta spec for it was ever produced. The dependency-upgrade work that did happen is captured here as part of `toolchain-refresh`'s delivered behaviour; `dependency-refresh` itself is not represented as a separate capability and should be treated as an unresolved gap, not as separately delivered behaviour.

## Boundaries

- Affected code: `Cargo.toml` dependency constraints, `rust-toolchain.toml`, CI workflow/toolchain configuration, one test helper (`peel_to_commit_in_place()` → `peel_to_commit()`).
- Deferred: some transitive `gix` family entries (e.g. `gix-url 0.32.0`) had not fully converged; noted as a candidate for further bounded follow-up slices.

## Capability

- New: `toolchain-refresh` — defines and maintains a current supported Rust/tooling baseline for `repostats`.
