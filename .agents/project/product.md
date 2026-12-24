# Product

`repostats` is a local-first repository analysis tool with a plugin-based architecture. It analyses git repositories on the user's own machine and surfaces statistics and insights through pluggable output formats.

## Users

Developers and teams analysing their own git repositories, locally. No multi-tenant or hosted-service use case.

## Durable constraints

- Local-first: scanning and analysis happen against the local filesystem/git object database, not a remote service.
- Plugin-driven: analysis behaviour and output formatting are intended to be extensible via plugins, not hard-coded into the core engine.

## Intended direction

- `repostats` is steered toward a reusable repository-analysis engine/library with CLI behaviour as a separate, thinner layer on top.
- Plugins should declare the analysis they need so scanning is requirement-driven, rather than the scanner doing fixed, unconditional work.
- The public library surface is intended to narrow over time so future consumers (CLI, and a planned Tauri desktop app — see `api-standards.md`) depend on a stable library contract rather than internal application wiring.
- Built-in plugins exist today; external, dynamically loaded plugins are an intended future capability (see `.specle/specs/define-external-plugin-contract/` and `.specle/specs/implement-external-plugin-loading/`).

See `.agents/project.md` for the fuller subsystem-level architecture description.
