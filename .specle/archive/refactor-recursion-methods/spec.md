# Refactor recursive scanner helper methods

## Problem

The remaining scanner-side `clippy::only_used_in_recursion` findings came from private recursive helper methods whose `self` parameter was not actually used for instance state.

## Outcome

- Refactored recursive scanner helper methods that only used `self` for recursive calls into private associated functions or private free functions.
- Preserved the existing behavior of tree counting and recursive extraction logic.
- Kept the change local to scanner git operation helpers with no runtime behavior changes.

## Boundaries

- Affected code: `src/scanner/task/git_ops.rs` (private helper method shapes only).
- No new dependencies.

## Capability

- New: `recursion-helper-cleanup` — scanner recursive helper structure so recursive tree-processing logic does not require unused instance parameters.
