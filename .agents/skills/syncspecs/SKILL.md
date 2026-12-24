---
specle_managed: true
specle_version: "1.1.0"
name: syncspecs
specle_group: Coordination
description: >-
  Synchronise pending Specle inventory records through the configured delivery model.
usage: >-
  Use to preview, deliver or check changes in the Specle specs and archive without including other work.
---

# Synchronise Specle inventory

Deliver additions, changes, deletions and archive moves under `.specle/specs/`, `.specle/archive/` and `.specle/capability/`. These are file changes: do not distinguish cancellations, spec kinds or lifecycle statuses. Synchronise whole spec directories, preserving any user-owned `references/` material without interpreting or reconstructing it. Do not select, activate or complete a spec.

Use the current worktree root. Read `.agents/policies/{lifecycle,delivery}.md`, project delivery policy and `.agents/project/delivery.json`. The project determines the delivery model, target branch, optional remote, branch prefix, change-request integration and authority for external writes. If a required setting or operation is unavailable, report it and stop before the affected action. Git is the common interface; do not assume a hosting provider or particular client.

## Modes

- **Preview:** list pending inventory paths and the delivery actions that would apply, without writing files, changing Git state or calling remote services. An optional spec name limits the listing to that spec under `.specle/specs/` and `.specle/archive/`; do not infer a capability filename from the spec name. Preview remains available while work is active. Report blockers without changing them.
- **Deliver:** use the delivery procedure below. The user’s request and project delivery policy govern authority for each operation.
- **Check:** inspect the change request in `.specle/sync.json`, then finalize if merged or clear the record if closed without merge. Check may run on the recorded sync branch. Never treat an open request as merged.

## Inspect and preflight

1. Inspect all three inventory directories using Git status with untracked files included and index refresh disabled, retaining both sides of renames. Preview each relevant addition, modification, deletion or archive move; show the configured delivery actions. If no inventory changes exist, report that and do not create a commit.
2. For delivery or check, first inspect `.specle/current-change` and stop immediately if a spec is selected, before inspecting or modifying `.specle/current-sidecars`. Then inspect the sidecar registry; no active sidecar is allowed. Validate sidecar names according to lifecycle policy. Remove and report entries whose spec directory no longer exists, preserving other entries; remaining entries block the operation. Preview reports these conditions without changing the registry.
3. For delivery, require the configured default branch to be checked out. Check may run on the recorded sync branch. Reject unresolved inventory conflicts and paths with both staged and unstaged inventory changes; do not silently choose a version. Preserve unrelated staged, unstaged and untracked files. If a pending request is already recorded, check it before creating another.
4. Confirm the entire selected change set is inside `.specle/specs/`, `.specle/archive/` and `.specle/capability/`. Never stage, commit or include `.specle/current-change`, `.specle/current-sidecars`, `.specle/context.json` or other paths. A cancellation is an archive move and needs no separate handling.

## Deliver

For branch delivery, create a fresh `<prefix>/specle-sync-<compact-uuid>` branch from the checked-out configured default branch; use the configured prefix or `sync` by default. Do not overwrite an existing branch. For direct delivery, remain on the default branch. Use the concrete pending paths identified by Git for scoped staging and commit, including tracked deletions and both sides of moves. Do not pass an empty, untracked inventory directory as a Git path argument. Preserve path boundaries when handling names. Preserve unrelated staged changes; do not use a blanket commit. Check the resulting commit's paths and stop if the scoped commit or branch switch fails.

- **Local:** commit directly on the default branch.
- **Local branch:** commit on the sync branch, return to the configured default branch and merge the sync branch. Push the default only when project policy requires it.
- **Shared upstream:** commit on the configured default branch and push to its configured remote.
- **Shared upstream with branch and change request:** push the sync branch to the configured remote and use the project-selected integration to create the change request. Immediately write `.specle/sync.json` as described below, before requesting auto-merge. Then request auto-merge when supported and permitted by policy, using the configured merge method or `merge` by default. If the auto-merge request fails, report the failure and retain the tracking record and sync branch for a later check. Keep the sync branch checked out until the request is finalized.

For branch switches and finalization, preserve unrelated work. Attempt the switch, merge or synchronization with unrelated work in place; do not stash proactively. If Git refuses because unrelated local work would be overwritten, and no merge is in progress, record the current stash reference and use `git stash push --include-untracked` with a descriptive message. Identify the new stash, retry the blocked operation, then restore that specific stash with its index state. Drop it only after a successful restore. Never discard work or overwrite another stash. If a merge has entered a conflict state, or if a switch, merge, push or restoration otherwise fails, report the state and retain recoverable work, including the stash, for manual handling.

## Track and check a change request

For an opened change request only, write `.specle/sync.json` atomically as ignored worktree-local state. Record the configured target and remote, sync branch, and credential-free request reference and identity needed by the configured integration. Preserve any existing ignore rules and ensure this file is ignored. If recording fails after the request is created, report the error and the request and branch for manual recovery; do not claim tracking succeeded.

On check, read the recorded identity and ask the project-selected integration for its state. An open request retains its record and branch. A closed, unmerged request removes the record without auditing its closure. A merged request returns to the configured default branch, synchronizes it from the configured remote according to policy, restores unrelated work, and removes the record only after successful finalization. Report an error and retain the record if finalization fails. Do not create another request, invent a resume protocol, or inspect multiple push URLs.

## Output

Report the preview or delivery scope, relevant branch and request reference, and whether synchronization is complete or awaiting a request. When a request is open, clearly tell the user to invoke `syncspecs check` after it merges to return to the default branch and finalize synchronization. Report errors and manual recovery details when applicable. Do not assume or prescribe a backend-specific command or terminology.
