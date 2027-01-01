# Refactor: Relocate `ScanRequires` to a neutral core module

## Current state

`ScanRequires` (a `u64` bitflags type) is defined in `src/scanner/types.rs` and re-exported
from `src/scanner/api.rs`. It expresses what scan data a plugin needs (commits, file changes,
file content, history, suppress-progress, file info), with flags that include their own
dependencies (e.g. `FILE_CONTENT` implies `FILE_CHANGES` implies `COMMITS`).

Despite being scanner-owned, it is a two-sided contract:

- **Scanner** defines it and uses it internally (`src/scanner/task/core.rs`) to decide what data
  a `ScanTask` must produce.
- **Plugin** declares and aggregates it, importing the type from scanner to do so:
  - `Plugin::requirements()` (`src/plugin/traits.rs:24,48-49`) — every plugin's declared need.
  - `PluginInfo.required` (`src/plugin/types.rs:6,18`) — stored per-plugin metadata.
  - `PluginManager::get_plugin_requirements()` (`src/plugin/manager.rs:254`) — per-plugin lookup.
  - `PluginManager::get_combined_requirements()` (`src/plugin/manager.rs:378-379`) — aggregates
    across all active plugins.
  - `PluginService::combined_requirements()` (`src/plugin/api.rs:132`) — stable facade exposing
    the aggregate.
  - Builtin plugins `src/plugin/builtin/output/mod.rs:23` and `src/plugin/builtin/dump/mod.rs:20`
    also import it directly.
- One test, `src/app/cli/tests/display_tests.rs:8`, imports it outside both modules.

This makes plugin code depend on a scanner-internal type to satisfy its own trait contract, and
makes plugin-manager own aggregation logic over a type it does not define. Neither module's
ownership of `ScanRequires` is correct: scanner owning it forces plugin to reach into scanner;
plugin owning it would force scanner to reach into plugin. It is a contract between the two,
and belongs to neither.

## Target state

- `ScanRequires` (the bitflags type, its constants, and its `BitOr`/`BitOrAssign`/`BitAnd` and
  helper-method impls) moves to a new module, `src/core/requirements.rs`, under `src/core/`,
  which neither scanner nor plugin owns. `src/core/types.rs` (or `src/core/api.rs` if one
  exists) exposes it as part of core's own stable surface.
- `src/scanner/types.rs` no longer defines `ScanRequires` and `src/scanner/api.rs` no longer
  re-exports it. There is no compatibility seam through scanner: removing scanner as a waypoint
  for this type is the point of this refactor, not an incidental detail. Scanner-internal code
  (`src/scanner/task/core.rs` and others) imports `ScanRequires` from `crate::core::requirements`
  (or core's own `api.rs`) exactly as plugin-side code does — scanner has no special or shorter
  path to it.
- Plugin-side code (`src/plugin/traits.rs`, `src/plugin/types.rs`, `src/plugin/manager.rs`,
  `src/plugin/api.rs`, `src/plugin/builtin/output/mod.rs`, `src/plugin/builtin/dump/mod.rs`) is
  repointed to import `ScanRequires` from `crate::core::requirements` (or core's `api.rs`)
  directly. None of these imports `crate::scanner::types` or `crate::scanner::api` for this
  type any more.
- `src/app/cli/tests/display_tests.rs` is repointed the same way.
- Any external/downstream code that imported `ScanRequires` via `scanner::api` breaks and must
  be updated to import from core instead. This is an intentional, visible break, not an
  oversight: it is how the seam is actually removed rather than just hidden.
- No bit values, flag semantics, or dependency-inclusion behaviour changes. The type's public
  API (`NONE`, `COMMITS`, `FILE_CHANGES`, `FILE_CONTENT`, `HISTORY`, `SUPPRESS_PROGRESS`,
  `FILE_INFO`, `from_bits`, `bits`, `is_empty`, `contains`, `union`, `intersection`,
  `difference`, `requires_*`, `suppresses_progress`, operator impls) is unchanged in shape; only
  its module path changes, and every caller's import statement changes with it.

## Behavioural invariants

- Every existing call site continues to compile and behave identically; this is a structural
  move with no observable behaviour change.
- `ScanTask`'s requirement-driven behaviour (`src/scanner/task/core.rs`) is unchanged.
- `PluginManager::get_combined_requirements()` / `PluginService::combined_requirements()`
  continue to return the same aggregate value for the same active-plugin set.
- The flags' bit values and inclusion semantics are identical before and after the move; only
  the module path that defines and exports them changes.

## Baseline evidence to establish

- Full test suite passes before and after the move (particularly
  `src/scanner/task/tests/requirements.rs`, `src/scanner/task/tests/*` that construct
  `ScanRequires` values, and `src/plugin/traits.rs`/`src/plugin/manager.rs` unit tests that
  assert on `ScanRequires::NONE`).
- `cargo build`/`cargo check` clean with no new warnings from the relocated imports.

## Approach

1. Create `src/core/requirements.rs` containing the `ScanRequires` type, its constants, and all
   existing impls, moved verbatim from `src/scanner/types.rs`.
2. Register the new module in `src/core/mod.rs` and expose it from core's own stable surface
   (matching ADR-0001's minimum-first export-boundary policy).
3. Delete the `ScanRequires` definition from `src/scanner/types.rs` and remove its re-export
   from `src/scanner/api.rs`. Scanner keeps no path to this type other than importing it from
   core like every other caller.
4. Repoint every internal caller — scanner (`src/scanner/task/core.rs` and any other
   scanner-internal use), plugin-side (`traits.rs`, `types.rs`, `manager.rs`, `api.rs`, the two
   builtin plugins) — to import `ScanRequires` from `crate::core::requirements`/core's `api.rs`.
5. Repoint `src/app/cli/tests/display_tests.rs`'s import the same way.
6. Run the full test suite and quality gates; no behavioural change is expected, so any diff in
   test outcomes indicates a mistake in the move, not an intended change.

## Boundaries

- This refactor does not change flag bit values, add new flags, or alter requirement-inclusion
  semantics.
- This refactor does not touch `PluginManager::get_combined_requirements()`'s aggregation logic
  or move it elsewhere; relocating that logic (e.g. into a future orchestrator) is out of scope
  here and is handled by the dependent change below.
- This refactor does intentionally remove `scanner::api`'s/`scanner::types`'s re-export of
  `ScanRequires`. No caller, internal or external, imports this type via scanner after this
  change; that removal is the change's purpose, not a side effect to avoid.

## Dependency relationship

`add-repostats-orchestrator` depends on this refactor: its plan to move
`combined_requirements()`-style aggregation into the orchestrator assumes `ScanRequires` is
owned by a neutral module rather than by scanner, so the orchestrator does not have to import
it from either side it mediates between. This is an explicit, user-directed dependency, not an
inferred one; `add-repostats-orchestrator`'s own artifacts should record this refactor as a
prerequisite.
