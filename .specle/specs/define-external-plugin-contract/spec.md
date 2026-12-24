# Define external plugin contract

## Problem

`repostats` is intended to support externally developed plugins, loaded dynamically at runtime, in addition to its built-in plugins. No single contract currently governs that: the historical in-tree refactor attempt, an exploratory local manifest, and the separate `../repostats-plugins` project disagree on manifest shape, exported-symbol expectations, plugin metadata, and version-compatibility rules.

## Outcome

A single, explicit external plugin contract exists and is documented, covering:

- the canonical manifest format for external plugins;
- how plugin metadata maps to runtime discovery and command exposure;
- the compatibility contract between `repostats` and external plugin crates, including API version expectations;
- the expected relationship between `repostats` and `../repostats-plugins`.

This is a definition change: it establishes the contract that `implement-external-plugin-loading` depends on, but does not itself implement loading.

## Boundaries

- Affected code/docs: `src/plugin/*`, `plugins/test.yaml`, `../repostats-plugins/*`, and architecture documentation.
- Affected systems: plugin discovery, runtime loading, plugin versioning, and the external plugin developer workflow.
- Out of scope: implementing the loader itself (see `implement-external-plugin-loading`).

## Capability

- New: `external-plugin-contract` — the manifest, binary, and compatibility contract for externally developed `repostats` plugins.
