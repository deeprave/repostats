# Refactor ScannerTask initialization

## Problem

`ScannerTask::new(...)` carried too many flat constructor arguments and mixed required scanner runtime dependencies with optional or configuration-driven state, triggering `clippy::too_many_arguments` and obscuring which inputs were fundamental to normal scanner operation.

## Outcome

- Refactored `ScannerTask` initialization so required dependencies remain explicit and optional/configured state moved into a builder-style initialization flow.
- Kept `QueuePublisher` as a required constructor dependency because normal scanner operation publishes scan output to the queue.
- Made scanner configuration concerns such as requirements, query parameters, and checkout manager opt-in through builder or `with_*` style configuration.
- Allowed notification manager injection to remain optional, with the global notification service providing a default for normal runtime usage.

## Boundaries

- Affected code: `src/scanner/task/core.rs`, `src/scanner/manager.rs`, scanner task tests and helper constructors.
- No new external dependencies required.

## Capability

- New: `scannertask-init-boundary` — a clear initialization contract for `ScannerTask` that distinguishes required scanner runtime dependencies from optional or configuration-driven state.
