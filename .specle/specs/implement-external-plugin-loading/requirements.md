## ADDED Requirements

### Requirement: External plugins are discovered from configured search paths
The scanner/plugin subsystem SHALL discover external plugins by scanning configured search paths for plugin manifests.

#### Scenario: Plugin discovered from a configured path
- **WHEN** a configured search path contains a valid external plugin manifest
- **THEN** the plugin discovery process finds and registers that plugin as a candidate

### Requirement: Plugin manifests are parsed and matched to shared library files
The plugin loader SHALL parse discovered manifests and resolve the shared library file each manifest refers to.

#### Scenario: Manifest resolves to a library file
- **WHEN** a discovered manifest is parsed
- **THEN** the loader resolves it to the matching shared library file on disk

### Requirement: External plugins are loaded dynamically and validated before activation
The plugin loader SHALL load external plugins dynamically and validate their compatibility, per the external plugin contract, before activating them.

#### Scenario: Compatible plugin loads successfully
- **WHEN** a discovered external plugin passes compatibility validation
- **THEN** the loader dynamically loads it and makes it available for activation

#### Scenario: Incompatible plugin is rejected
- **WHEN** a discovered external plugin fails compatibility validation
- **THEN** the loader does not activate it and reports why

### Requirement: Discovered external plugins integrate with the existing plugin manager
Discovered and loaded external plugins SHALL integrate with the existing plugin manager and built-in discovery flow, rather than requiring a separate activation path.

#### Scenario: External plugin appears alongside built-in plugins
- **WHEN** an external plugin has been successfully loaded
- **THEN** the plugin manager treats it consistently with built-in plugins for lifecycle and discovery purposes
