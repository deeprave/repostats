## Added

### sha256-repository-support

Added all requirements from `requirements.md` in this record to `.specle/capability/sha256-repository-support.md`:

- Scanner opens SHA-256 repositories
- Commit and object identifiers are not truncated or corrupted
- Commit traversal, diff analysis, and file extraction work on SHA-256 repositories

Verified against both SHA-1 and SHA-256 fixtures; 596/596 tests passing, 0 `cargo audit` vulnerabilities, merged to `main` via PR #71.
