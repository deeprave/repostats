## ADDED Requirements

### Requirement: CLI-specific modules move to a dedicated top-level layer
CLI-specific code SHALL be organized under a clearer top-level CLI layer, separate from the reusable engine/library modules.

#### Scenario: CLI code is located under a dedicated layer
- **WHEN** a contributor looks for CLI startup, argument handling, or display code
- **THEN** that code lives under a clearly identifiable top-level CLI layer rather than being mixed into library modules

### Requirement: Coupling between the CLI entry path and the library is reduced
The CLI entry path SHALL depend on the reusable engine/library through its stable public surface rather than reaching into internal library wiring.

#### Scenario: CLI depends only on the public library surface
- **WHEN** CLI startup code calls into the engine/library
- **THEN** it does so through the library's public API rather than internal implementation details

### Requirement: The public lib.rs surface reflects the intended library contract
`lib.rs` SHALL expose a public surface that reflects the project's intended reusable-library contract, rather than application wiring details.

#### Scenario: lib.rs exposes library-oriented modules
- **WHEN** an external consumer inspects the crate's public API from `lib.rs`
- **THEN** the exposed surface reflects subsystem/library concerns, not CLI-specific or application-wiring concerns
