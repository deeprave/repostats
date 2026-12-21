# Design

## Context

`Cargo.toml` currently pins `gix = "0.81"` (features: `blocking-network-client`), with `gix-object = "0.51"`, `gix-protocol = "0.52"`, `gix-transport = "0.48.0"`, and `gix-url = "0.33.1"` as separate direct dependencies. `cargo tree -i gix-date` shows two resolved versions: `gix-date 0.15.6` (pulled in directly by `gix` 0.81) and the vulnerable `gix-date 0.10.7` (pulled in transitively through the pinned `gix-object`/`gix-protocol`/`gix-transport` requirements, which have not moved in lockstep with `gix` itself). The current latest `gix` release is 0.91.0 (MSRV 1.82), well under the project's current `1.100.1` toolchain pin.

See `proposal.md` - Why for the motivating security and SHA-256 gaps this closes.

`src/scanner/task/git_ops.rs` has ~9 call sites that either truncate an object ID to 40 hex characters with `to_hex_with_len(40)` or round-trip through `gix::ObjectId::from_hex` on a string built that way. `src/plugin/builtin/dump/format.rs` separately byte-slices `CommitInfo::hash` with `&commit_info.hash[..8]` to build a display short-hash; this is safe for either hash length today (both are ASCII hex), but is included here because it is the other place a "hash is some assumed length" mental model shows up, and should be covered by the same test pass. `src/scanner/types.rs`'s `CommitInfo::hash`/`short_hash`/`parent_hashes` are already plain `String`, so no struct-level change is needed there.

The existing `thread-safe-gix-boundary` spec requires that `ScannerTask`/`ScannerManager` store `gix::ThreadSafeRepository` in shared state and materialize `gix::Repository` at operation boundaries, and explicitly says that boundary work must not require replacing the `gix` crate family. A version upgrade within the same family does not conflict with that: `gix::ThreadSafeRepository` and `gix::Repository` keep the same role across the upgrade, only their internal `ObjectId` representation changes size when `sha256` is enabled.

## Goals / Non-Goals

**Goals:**
- Converge the resolved dependency graph onto a single current `gix-date` (and related sub-crate) version, closing RUSTSEC-2025-0140 and the 5 open Dependabot alerts.
- Enable reading and writing SHA-256 object IDs via `gix`'s `sha256` feature.
- Remove every place scanner code assumes a 40-character hex object ID.
- Keep the `thread-safe-gix-boundary` repository-handle pattern intact.
- Land the gix bump and the SHA-256 fixes in one change, since they share the same dependency work and the hex-truncation fixes are small.

**Non-Goals:**
- Fetching from a SHA-256 remote over the network. The scanner's primary path is local repository discovery and scanning; network fetch exists for other purposes. If `gix-protocol` has shipped SHA-256 negotiation fixes as part of a version in the upgraded range, that is incidental, not a goal this change verifies with its own test.
- Migrating `serde_yaml` or addressing the unmaintained-crate warnings (`chrono`, `chrono-tz`, `unsafe-libyaml`). Those are tracked separately and do not block SHA-256 support.
- Re-architecting how `ScannerTask`/`ScannerManager` store repository handles. The thread-safe boundary pattern stays as-is.

## Decisions

### Decision: Upgrade `gix` and its pinned sub-crates together, in one slice
Bump `gix` to 0.91 (or the latest release at implementation time) and, in the same commit, align `gix-object`, `gix-protocol`, `gix-transport`, and `gix-url` to the versions that release actually depends on, rather than leaving them as independently-pinned requirements.

Rationale:
- The sub-crate pins are the direct cause of the stale `gix-date 0.10.7` in the resolved graph; bumping only `gix` would not necessarily move them.
- `gix-protocol >= 0.63` is needed for correct `object-format` negotiation; an inconsistent sub-crate set risks silently keeping an older, incompatible one.
- Treating this as one slice keeps the change attributable: "the gix family moved together" is easier to reason about than partial bumps across several commits.

Alternatives considered:
- Bump `gix` alone and let `cargo update` pull sub-crates forward opportunistically: rejected, because the direct pins in `Cargo.toml` would still constrain resolution and likely leave the vulnerable `gix-date` in place.
- Accept the Dependabot PRs individually: rejected (already observed failing CI, since each bumps one sub-crate without moving `gix` itself, producing a version mismatch).

### Decision: Treat `ObjectId` as opaque; stop truncating and re-parsing
Replace every `to_hex_with_len(40).to_string()` followed by later `gix::ObjectId::from_hex(...)` round-trip with either passing the `ObjectId` directly, or calling `to_hex()` (full length) when a string is genuinely needed (e.g. for the `CommitInfo.hash` field).

Rationale:
- `to_hex_with_len(40)` silently discards the back half of a 64-character SHA-256 hex string; this is a correctness bug, not just a style issue, once SHA-256 is enabled.
- Passing `ObjectId` directly where possible avoids an unnecessary string round-trip.

Alternatives considered:
- Keep string round-trips but change `40` to the hash's actual hex length everywhere: rejected as more invasive and still allocation-heavy compared to passing `ObjectId` through.

### Decision: Keep the `&commit_info.hash[..8]` short-hash display as byte-slicing, but add it to the test matrix
`CommitInfo::hash` is a `String` of hex digits (ASCII), so slicing the first 8 bytes is well-defined and correct for both 40-character and 64-character hashes. No code change is required here, but the SHA-256 test fixtures should exercise the dump/output formatter to confirm this assumption holds in practice.

Rationale:
- Avoids speculative rework of working code.
- Still closes the gap identified while researching the hex-truncation issue: this call site was not in the original `WORK-NEEDED.md` list and is worth verifying explicitly rather than assuming.

### Decision: Add SHA-256 fixtures alongside existing SHA-1 fixtures, not as a replacement
Wherever scanner tests build a temporary repository fixture, add a SHA-256 variant (`git init --object-format=sha256`) next to the existing SHA-1 one, and run the same assertions against both where practical.

Rationale:
- SHA-1 repositories remain the common case; this change must not regress them.
- Parallel fixtures make it obvious which assertions are hash-length-sensitive.

Alternatives considered:
- Parameterize every existing test over both hash kinds: considered too large a test-suite rewrite for this change; targeted new tests on the traversal/diff/extraction paths are enough to cover the new capability's scenarios.

## Risks / Trade-offs

- [17 (now ~10) `gix` releases between current and target may include breaking API changes beyond what `WORK-NEEDED.md` catalogued] -> Budget time for compiler-error-driven fixup after the version bump; land the dependency bump and fixups as one reviewable slice before adding SHA-256 fixtures, so breakage is attributable to the bump itself.
- [Enabling the `sha256` feature changes `gix::ObjectId`'s size, which could affect any code that assumes a fixed in-memory layout] -> Grep for other places `ObjectId` is stored in fixed-size buffers or serialized with an assumed length before considering the change complete.
- [`gix-protocol`'s SHA-256 remote negotiation is a non-goal here, but a partial upgrade could leave fetch-from-SHA-256-remote half-working] -> Scope network fetch explicitly out of this change's test matrix (see Non-Goals); file a follow-up if a concrete need for SHA-256 remote fetch arises.
- [Toolchain bump interacting with the gix bump] -> Not expected to be an issue (`gix` 0.91 MSRV 1.82 < current pin 1.100.1), but confirm after the bump rather than assuming.

## Migration Plan

1. Bump `gix` and align `gix-object`/`gix-protocol`/`gix-transport`/`gix-url`; run `cargo update`.
2. Work through compiler errors from the version jump; this is expected to be the bulk of the effort.
3. Fix the hex-truncation call sites in `git_ops.rs` listed in the proposal's Impact section.
4. Run `cargo audit` to confirm RUSTSEC-2025-0140 is cleared and no new advisories were introduced.
5. Add SHA-256 fixtures and the new tests described in the `sha256-repository-support` spec.
6. Run the full suite (`cargo check --all-targets --all-features`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo nextest run`) against both SHA-1 and SHA-256 fixtures.
7. Confirm the 5 open Dependabot alerts close automatically once the dependency graph updates reach `main`.

Rollback strategy: this is a single dependency-and-fixup slice; if the `gix` jump proves too disruptive, revert the `Cargo.toml`/`Cargo.lock` change and the dependent source fixes together rather than attempting a partial rollback.

## Open Questions

- Whether any currently-open Dependabot PR (`gix-protocol`, `gix-object`, `gix-url`) can be closed by GitHub automatically once this change merges, or whether they need to be closed manually - not expected to change the approach either way.
