# Tech stack

## Language and toolchain

- Rust, edition 2021.
- Toolchain pinned via `rust-toolchain.toml`: channel `1.100.1`, `minimal` profile, with `rustfmt` and `clippy` components only.
- `Cargo.lock` is intentionally not tracked; dependency resolution comes from `Cargo.toml` manifest constraints.

## Build and packaging

- Cargo workspace with a single package (`repostats`), producing both a binary (`src/main.rs`) and a library (`src/lib.rs`, crate types `rlib` and `cdylib`).
- `build.rs` drives build-time code generation (version/author info).

## Key dependencies

- `tokio` — async runtime (multi-thread, sync, time, fs, signal features).
- `gix` (with `sha256` feature) plus pinned `gix-object`/`gix-protocol`/`gix-transport`/`gix-url` sub-crates — git repository access, aligned deliberately as one dependency slice to avoid version skew (see the `thread-safe-gix-boundary` and `sha256-repository-support` capability records).
- `clap` — CLI argument parsing.
- `serde`/`serde_json`/`serde_yaml`/`toml` — serialization.
- `flexi_logger` — logging (see `logging.md`).
- `reqwest` (rustls, no default features) — HTTP, used via `gix-transport`'s network client feature.
- `dashmap`, `inventory`, `once_cell` — concurrency/registration primitives supporting the plugin and service-facade architecture.
- `dunce` — Windows path canonicalisation without the `\\?\` prefix.
- `libloading` — dynamic library loading, anticipating external plugin support.

## Architecture

Subsystem split under `src/`:

- `app` — CLI startup, argument handling, display, orchestration.
- `core` — shared utilities (logging, validation, retries, versioning, shutdown, error handling).
- `notifications` — event publication/subscription, the application's global event bus.
- `plugin` — built-in plugin support, lifecycle management, discovery scaffolding, the external-plugin boundary.
- `queue` — internal message queue, publishers, consumers, typed queue helpers.
- `scanner` — repository validation, scan coordination, checkout support, git operations, scan message generation.

Each subsystem exposes a stable public boundary through its own `api.rs` module (`NotificationService`, `PluginService`, `QueueService` facades), not through `mod.rs` or broad crate-level re-exports — see the `service-facades` capability record and `ADR-0001`/`ADR-0002`/`ADR-0003` under `.specle/adr/`.

## Implementation conventions

- Minimum-first public API surface; prefer deleting unused/speculative code over keeping it behind `#[allow(dead_code)]` (see `ADR-0004` and the `dead-code-audit` capability record).
- Small, reviewable changes preferred over large architectural rewrites, especially when reconciling with the preserved historical refactor material referenced in `.agents/project.md`.
