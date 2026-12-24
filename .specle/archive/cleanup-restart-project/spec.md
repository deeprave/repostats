# Clean up and restart the project

## Problem

The repository entered this change in the middle of a large refactor and was not in a trustworthy working state. The project needed to restore a compilable baseline, isolate the interrupted refactor for later analysis, and preserve enough context to understand what the refactor was trying to achieve before resuming structural work.

## Outcome

- Restored the project to a known-good source layout by separating the in-progress refactor from the working tree and re-establishing a stable `src/` baseline.
- Preserved the interrupted refactor in a side location so its intent and useful code remain available for later review.
- Reviewed non-`src/` refactor changes such as `Cargo.toml` and `build.rs` after the source tree was stabilized.
- Documented the current baseline architecture, including the major modules and subsystem relationships, and the gap between the built-in plugin model and the intended external plugin model.

This change also proposed a second capability, `architecture-documentation`, covering the architecture write-up itself. That write-up was never consolidated as its own capability; its substance now lives as plain project context in `.agents/project.md`, not as a tracked capability record.

## Boundaries

- Affected code: `src/`, preserved refactor trees under `../repostats-refactor/`, `Cargo.toml`, `build.rs`, repository guidance and architecture documentation.
- Adjacent context: `../repostats-plugins` as the intended external plugin development project.

## Capability

- New: `project-restoration` — the repository behaviours required to restore a compilable baseline while preserving interrupted refactor work for later review.
