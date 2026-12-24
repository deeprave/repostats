## Added

### thread-safe-gix-boundary

Added all requirements from `requirements.md` in this record to `.specle/capability/thread-safe-gix-boundary.md`:

- Shared scanner state uses thread-safe repository handles
- Repository validation occurs before shared conversion
- Git operations materialize thread-local repositories at execution boundaries
- Shared scanner API exposes repository access through the new boundary
