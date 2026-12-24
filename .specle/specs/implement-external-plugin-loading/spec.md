# Implement external plugin loading

## Problem

The active baseline only has a placeholder external plugin loader. A real implementation direction exists in the preserved historical refactor, using manifests and dynamic library loading, but it has not been resumed as deliberate, focused work.

## Outcome

`repostats` discovers, validates, and dynamically loads external plugins at runtime:

- discovers plugins from configured search paths;
- parses plugin manifests and resolves matching shared library files;
- loads external plugins dynamically and validates compatibility before activation;
- integrates discovered external plugins with the existing plugin manager and built-in discovery flow.

## Boundaries

- Affected code: `src/plugin/discovery.rs`, `src/plugin/external/*`, plugin manager integration, and supporting dependency usage in `Cargo.toml`.
- Affected systems: runtime plugin discovery, dynamic loading, manifest parsing, and plugin activation order.
- This change implements a manifest/compatibility contract that is not yet defined. The original OpenSpec proposal framed loader work as following a separate contract-definition change (`define-external-plugin-contract`), but neither is activated, and no binding dependency is recorded here per Specle's change-independence rule — `define-external-plugin-contract` must be deliberately activated and completed, or the decision made explicitly, before this change's design can assume a concrete contract to implement.

## Capability

- New: `external-plugin-loading` — discover, validate, and dynamically load external `repostats` plugins at runtime.
