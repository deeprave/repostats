## ADDED Requirements

### Requirement: A canonical external plugin manifest format is defined
The project SHALL define a single canonical manifest format for external plugins, replacing the current disagreement between the preserved refactor, the exploratory local manifest, and `../repostats-plugins`.

#### Scenario: Manifest format is documented
- **WHEN** a contributor or external plugin author needs to know the manifest shape
- **THEN** the project documentation describes one canonical manifest format, not several competing drafts

### Requirement: Plugin metadata maps to runtime discovery and command exposure
The manifest contract SHALL define how plugin metadata maps to runtime discovery and to the commands a plugin exposes.

#### Scenario: Metadata fields are documented
- **WHEN** a plugin manifest declares metadata
- **THEN** the contract explains how that metadata is used for discovery and for exposing commands at runtime

### Requirement: A compatibility contract between repostats and external plugin crates is defined
The project SHALL define the compatibility contract between `repostats` and external plugin crates, including API version expectations.

#### Scenario: Version compatibility is checkable
- **WHEN** an external plugin declares an API version
- **THEN** the contract defines how `repostats` determines whether that plugin is compatible with the running version

### Requirement: The relationship with ../repostats-plugins is documented
The project SHALL document the expected relationship between `repostats` and the separate `../repostats-plugins` project.

#### Scenario: Relationship is explained
- **WHEN** a contributor reads the external plugin contract
- **THEN** the documentation explains how `../repostats-plugins` relates to `repostats`'s own external plugin support
