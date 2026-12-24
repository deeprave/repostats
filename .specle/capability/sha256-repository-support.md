# sha256-repository-support

## Purpose

Lets the scanner discover, open, and scan Git repositories that use the SHA-256 object format, in addition to the existing SHA-1 repositories, so repositories created with `git init --object-format=sha256` or newer Git defaults are not silently unsupported.

## ADDED Requirements

### Requirement: Scanner opens SHA-256 repositories
The scanner SHALL successfully open and validate a local repository whose object database uses the SHA-256 object format, using the same discovery and validation path used for SHA-1 repositories.

#### Scenario: Discovering a SHA-256 repository
- **WHEN** the scanner is pointed at a local path containing a repository initialized with `git init --object-format=sha256`
- **THEN** repository discovery and validation MUST succeed without error

### Requirement: Commit and object identifiers are not truncated or corrupted
Scanner output SHALL represent each object's full identifier without assuming a fixed 40-character (SHA-1) length, so a 64-character SHA-256 identifier round-trips intact through parsing, storage, and display.

#### Scenario: Full commit hash is preserved for a SHA-256 repository
- **WHEN** the scanner records the hash of a commit from a SHA-256 repository
- **THEN** the recorded hash MUST contain the object's full, untruncated hex identifier

#### Scenario: A full hex identifier round-trips through parsing
- **WHEN** scanner code converts an object identifier to a hex string and then parses that string back into an identifier
- **THEN** the parsed identifier MUST equal the original identifier, for both SHA-1 and SHA-256 repositories

#### Scenario: Short-hash display still produces a valid prefix
- **WHEN** output formatting derives an abbreviated display hash from a commit's full hash
- **THEN** the abbreviated hash MUST be a valid prefix of the full hash for both SHA-1 and SHA-256 repositories

### Requirement: Commit traversal, diff analysis, and file extraction work on SHA-256 repositories
The scanner's commit traversal, diff analysis, and file-content extraction SHALL function equivalently on SHA-256 repositories and SHA-1 repositories.

#### Scenario: Commit traversal over a SHA-256 repository
- **WHEN** the scanner traverses commit history in a SHA-256 repository
- **THEN** it MUST enumerate commits and their metadata without error or truncation

#### Scenario: Diff analysis over a SHA-256 repository
- **WHEN** the scanner computes a diff between commits in a SHA-256 repository
- **THEN** it MUST report changed files and change types equivalently to the SHA-1 case

#### Scenario: File content extraction from a SHA-256 repository
- **WHEN** the scanner reads a file's content as of a specific commit in a SHA-256 repository
- **THEN** it MUST return the correct file content using the repository's object database
