# Project Overview

`repostats` is a Rust application and library baseline being steered toward a reusable repository-analysis engine with plugin-driven behavior.

The codebase has a subsystem split that future work builds on:

- `app`
  - CLI startup, argument handling, display, spinner, and application orchestration.
- `core`
  - shared utilities such as logging, validation, retries, versioning, shutdown, and error handling.
- `notifications`
  - event publication and subscriber management for cross-subsystem coordination.
- `plugin`
  - built-in plugin support, plugin lifecycle management, discovery scaffolding, and the external-plugin boundary.
- `queue`
  - internal message queue, publishers, consumers, and typed queue helpers.
- `scanner`
  - repository validation, scan coordination, checkout support, git operations, and scan message generation.

## Intended direction

- keep the scanning engine usable as library functionality rather than a single hard-wired CLI flow
- let plugins declare the analysis they need so scanning can be requirement-driven
- preserve plugin-based output handling rather than baking report formats into the scanner itself
- narrow the public library surface so future external consumers depend on stable APIs instead of internal application wiring
- support externally developed plugins, loaded dynamically at runtime, alongside built-in plugins
- separate CLI-facing code from the reusable library surface

## Design input

Material preserved from an earlier, interrupted refactor attempt remains useful design input, not code to replay wholesale:

- `../repostats-refactor/src` — interrupted refactor source tree
- `../repostats-refactor/src.new` — preserved alternative source snapshot
- `../repostats-plugins` — a separate project providing context for the intended external plugin developer workflow

Treat existing service splits, plugin loading scaffolding, build-script changes, and non-trivial dependency additions in the active tree as potentially intentional unless disproven. Prefer small, reviewable changes that improve boundaries without destabilizing the verified baseline; keep the active `src/` tree authoritative, using preserved refactor trees only for comparison and selective extraction.
