---
specle_version: "1.0.0"
specle_managed: true
---

# Delivery policy

Specle separates local implementation quality from the event that delivers work to a shared repository or its users. This document describes portable delivery models; `.agents/project/delivery.md` selects a model and records that project's conventions.

## Portable models

### Local-only Git

Git is local to the project. A successful local review makes work `approved`. The applicable `commit` operation records the implementation commit as the delivery event and moves the work to `committed`. `complete` archives the record; it does not create PR-shaped completion evidence.

### Local branch

Work is committed and reviewed on a recorded local delivery branch. `complete` archives the delivery on that branch, then merges it into the configured local target branch. The local merge is the delivery event; no pull request or upstream is required.

### Local branch with upstream

Use the same local branch and merge workflow, then push the merged target to its configured upstream. The successful push is the shared-delivery event. If the push fails, retain the selection and resume the missing push through `complete` without repeating the merge or modifying the archive.

### Shared upstream, direct to the delivery branch

Git has a shared upstream, but work is committed directly to the configured delivery branch without peer review. A successful local review makes work `approved`. The applicable `commit` operation creates or updates the authorised shared-upstream implementation commit, records that delivery event, and moves the work to `committed`. `complete` archives the record without creating PR-shaped completion evidence.

### Shared upstream, branch and pull request

Git has a shared upstream and work is delivered through a branch and reviewable pull request or equivalent change request. A successful local review makes work `approved`. The `commit` operation creates or updates the approved branch delivery and records it as `committed`. The `complete` operation archives the record on that same PR, records immutable PR identity, requests auto-merge where permitted, and later synchronises the delivery branch after merge. Only if the original PR has already merged before archival delivery may completion use a `<delivery-branch>-complete` recovery PR.

## Policy boundary

Projects record their selected model and confirmed local policy in `.agents/project/delivery.md`. That document may define another model and may cover delivery branch, branch naming, commit title and message conventions, required checks, secret scanning, pull-request format or templates, the final delivery event, and authority for agent-performed external writes.

Unknown policy remains explicitly unestablished. Skills must not infer it from the available client, repository host, branch name, or a user mentioning a generic workflow.

## Lifecycle meanings

- `approved` means the local Specle review passed, or a spike investigation and experimental disposition are ready for delivery. It is not evidence that shared delivery or peer review is finished.
- `committed` means the implementation commit and applicable delivery evidence are recorded. It remains addressable for feedback until archival finalisation; the configured final delivery event may still be pending.
- `complete` means the archived record is terminal and archival finalisation has been recorded on its delivery path. A later explicit `complete` may resume an outstanding local merge or push, or inspect the original or recovery PR and synchronise after merge, without changing the archive.
- `cancelled` means the archived record intentionally ended without asserting delivery. It does not undo existing commits, branches, pull requests, merges, or published work.

External writes require both project policy and explicit user authorisation. A skill may provide exact instructions when either is absent.
