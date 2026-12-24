# Separate CLI from library

## Problem

`repostats` is intended to evolve toward a reusable engine/library with CLI behaviour as a separate layer. The preserved historical refactor shows an attempt to pull CLI code out of `app/cli` and narrow the library-facing surface, but that work needs to be resumed deliberately rather than replayed wholesale.

## Outcome

- CLI-specific modules move to a clearer top-level CLI layer.
- Coupling between the CLI entry path and the reusable engine/library modules is reduced.
- The public `lib.rs` surface is revisited so it reflects the intended library contract more clearly.

## Boundaries

- Affected code: `src/app/cli/*`, `src/app/*`, `src/main.rs`, `src/lib.rs`, and related core startup modules.
- Affected systems: application structure, library boundaries, and external consumer expectations.
- Related: builds on the stable subsystem facade boundaries already introduced by `service-facades`.

## Capability

- New: `cli-library-separation` — separation of CLI-facing code from the reusable `repostats` library surface.
