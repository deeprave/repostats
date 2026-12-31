## ADDED Requirements

### Requirement: Scanner and checkout-manager test/helper surface is audited structurally
The project SHALL audit the scanner and checkout-manager test/helper API surface as a structural whole, not as isolated methods reviewed independently.

#### Scenario: Audit covers the full test-support surface
- **WHEN** the scanner/checkout-manager test-support boundary is reviewed
- **THEN** the review covers every non-public entry point used by tests, not a partial subset

### Requirement: Integration tests depending on non-public access are identified and refactored
Integration tests that currently rely on non-public or shortcut access paths SHALL be identified and refactored to use public APIs and observable behaviour instead, wherever practical.

#### Scenario: A shortcut-dependent test is refactored
- **WHEN** an integration test is found to depend on a non-public scanner or checkout-manager entry point as a shortcut
- **THEN** the test is rewritten to exercise the same behaviour through a public API where one reasonably exists

### Requirement: Unjustified dead code and shortcut helpers are removed
Dead code, hidden shortcuts, and implementation-coupled helper entry points SHALL be removed where they are no longer justified by a concrete, reviewable need.

#### Scenario: Unjustified helper is removed
- **WHEN** a scanner or checkout-manager test-only helper has no concrete justification for remaining non-public and used as a shortcut
- **THEN** it is removed rather than retained

### Requirement: Remaining non-public API use is justified case by case
Any remaining non-public API use that cannot reasonably be replaced SHALL be examined case by case and kept only with an explicit, reviewable justification.

#### Scenario: A retained non-public helper has explicit justification
- **WHEN** a non-public scanner or checkout-manager entry point is retained after the audit
- **THEN** the retention is backed by an explicit justification that can be reviewed, not a lingering `#[allow(dead_code)]` alone
