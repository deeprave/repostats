# Refactor scanner to a thread-safe gix repository boundary

## Problem

The scanner service stored `gix::Repository` inside shared resources such as `ScannerTask`, which made the shared scanner service graph fail `Send`/`Sync` expectations and blocked stricter validation. `gix` already provides `ThreadSafeRepository` for this exact boundary.

## Outcome

- Replaced shared scanner-side storage of `gix::Repository` with `gix::ThreadSafeRepository` at the service boundary.
- Scanner construction and validation paths perform repository discovery and validation with a thread-local `Repository`, then convert to `ThreadSafeRepository` before storing shared state.
- Scanner task execution boundaries materialize a thread-local repository when needed and continue to pass `&gix::Repository` through existing helper methods.
- Preserved the shared-service model for `ScannerManager` and `ScannerTask` while removing the non-`Sync` repository handle from long-lived shared state.

## Boundaries

- Affected code: `src/scanner/manager.rs`, `src/scanner/task/core.rs`, `src/scanner/task/git_ops.rs`, scanner tests and helper constructors.
- Continues using the existing `gix` crate family; no git library replacement.

## Capability

- New: `thread-safe-gix-boundary` — a thread-safe scanner repository boundary using `gix::ThreadSafeRepository` for shared services and thread-local `gix::Repository` handles for git operations.
