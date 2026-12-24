---
specle_managed: true
specle_version: "1.1.0"
name: complete
specle_group: Integration
requires:
  - commit
  - triage
  - resolve
description: >-
  Finalise or resume archival delivery for a committed Specle change.
usage: >-
  Use after committed delivery to archive it on its existing delivery path, request final merge where applicable, or resume the missing finalisation phase.
lifecycle:
  accepts:
    - committed
    - complete
    - paused
  transitions:
    - from:
        status: paused
        kind: spike
      to:
        status: paused
        kind: spike
      next: activate
    - from: committed
      to: complete
    - from:
        status: committed
        kind: spike
      to:
        status: complete
        kind: spike
  terminal:
    - complete
---

# Complete delivery

`complete` is the sole normal finalisation workflow. A branch-and-pull-request delivery archive-finalises on its original open PR, pushes that archival update, and requests auto-merge. It creates a `<delivery-branch>-complete` recovery PR only when the original PR has already merged before archival delivery. Archive the complete spec directory, including any user-owned `references/` material, without interpreting or reconstructing it.

## Workflow

Before applying or recording a lifecycle transition, consult this skill's `lifecycle` frontmatter declaration. Immediately before each archival transition in every delivery path, check the archive milestone guidance in `.agents/policies/context.md`. After each member is durably archived, reconcile one milestone reflecting its actual outcome and evidenced delivery state. On an archival retry, reconcile missing context without modifying immutable archived records.

1. Read `.specle/current-change` when present, `.agents/policies/{lifecycle,delivery,context}.md`, applicable `.agents/steering/` overrides, `.agents/project/{delivery,context}.md`, and the target's current `status.json` delivery evidence. Context remains optional and never blocks completion. Re-read every state file immediately before changing its precise fields.
2. Select a locally selected or explicitly named target. A `paused` spike uses the progress-record delivery procedure below and returns without archival. Any other active target must be `committed`; an explicitly named independently delivered bugfix or refactor may be completed without changing the normal selection. An archived target must have `status: "complete"` and the evidence required by its configured resumable delivery model. A named non-selected target never replaces `.specle/current-change`. Archived PR sidecars and direct-delivery archives are not resumable; local-branch deliveries may resume as described below. For an active normal parent, derive linked sidecars only from its reciprocal concurrent-delivery declarations. Include only sidecars that are `committed` with the same delivery evidence; linked work not committed on that delivery remains active and cannot be completed.
3. Determine the delivery model and current phase. For either local-branch model, follow the local branch delivery section below; do not apply PR-specific steps. For other models, a branch target uses its recorded original PR and head branch until recovery begins; a recovery target uses its recorded `<delivery-branch>-complete` branch and PR. Require the checkout to equal that phase branch. On mismatch, report the current and expected branches and stop; do not stash, switch, or infer why the branches differ. If the original PR is closed without merge, stop and report that it cannot be finalised on that delivery path. Confirm every current external finding is terminally resolved before archive finalisation.
   Before archiving the delivered set, read each eligible active committed spec or sidecar's `capabilities.md` when present. Compare each specific intended change in its final proposal with the current `.specle/capability/` record, preserving unaffected requirements, scenarios and other content. An addition of an existing capability or deletion of a missing capability is a conflict; an update requires an existing capability that differs from the intended result. Present each conflict to the user and obtain direction. If the interaction between an intended change and current content is ambiguous, ask the user for direction before applying it. When applying a proposal would overwrite or delete an existing edit, preserve the edit, explain the conflict and suggest a course of action; do not classify all changed capability files as unrelated. Do not record a capability baseline. Prepare the agreed capability changes and archive mutation together. Before applying changes, capture recoverable preimages of the capability files, the delivered spec records and every active status record affected by dependency or reciprocal-link cleanup, including the absence of newly added files. If any application or archive mutation fails before archival succeeds, restore all those exact prior files and active spec states; report the error. If restoration fails, retain the recovery copies and report their locations for manual recovery. Once archival succeeds, include the affected capability paths in its delivery and resume any missing commit or push without applying the proposal again. A missing proposal means no capability changes. Cancellation never applies proposals. Do not add capability metadata or an extraction date to `status.json`. Preserve archived records on resumption.

4. For an active direct delivery, retain the implementation commit and branch already recorded by `commit`. Form the delivered-name set, re-read every other active `status.json`, remove only matching explicit dependencies and reciprocal links between completed members and surviving active siblings from both records before archival, retain links between members completed together, generate the target summary, set `status: "complete"` and `archived_at`, and archive the delivery set as one recoverable mutation. Do not add `delivery.completion` or fabricate PR evidence. Stage only those archive files, affected capability records and the changed, Git-tracked dependency and surviving-sibling relationship records, then commit and push the finalisation before clearing the matching selector. At the complete event, remove only actually completed sidecars from the local registry, independent of archive location. Report and resume any failed cleanup.
5. For an active branch delivery whose original PR is open, form the delivered-name set, re-read every other active `status.json`, remove only matching explicit dependencies, generate the target summary, add `delivery.completion` containing only the original PR `reference`, `head_branch`, and `target_branch`, set `status: "complete"` and `archived_at`, and archive the delivery set as one recoverable mutation. Preserve `updated_at` and unrelated fields. At the complete event, remove only actually completed sidecars from the local registry, independent of archive location; if cleanup fails, report it and retry without modifying archived records. Stage only those archive files, affected capability records and the changed, Git-tracked dependency and surviving-sibling relationship records, then commit and push this archival update to the same PR. The original delivery authority covers that update. Do not write an archival commit SHA or completion event.
6. If the original PR has already merged before archival delivery, synchronise the recorded target branch, then create or reuse `<delivery-branch>-complete`. Archive and commit the delivery set there, push it, and open the recovery PR under the additional delivery-authority boundary. This is the only permitted second PR. It only delivers the missed archive commit: do not add recovery identity to, or otherwise rewrite, the archive.
7. For PR delivery, after an archival update reaches its current PR, request auto-merge when the repository permits it. If CI, review, merge eligibility, or auto-merge enablement is outstanding, report that exact condition and retain the selector. Do not poll or subscribe for external updates.
8. For PR delivery, on explicit resumption, retry any outstanding completion-triggered local registry cleanup without changing archived records, then determine and perform only the first missing phase: archive mutation, archival commit, push, PR update or recovery PR, auto-merge request, merge confirmation, or target synchronisation. After the relevant original or recovery PR merges, synchronise its target branch without reset or force operations and remove only the matching selector. Do not change the archive during synchronisation.
9. A named non-selected target remains non-selected throughout.

## Paused spike progress delivery

For a paused spike, deliver its in-progress Specle records, not the experimental WIP. When retained WIP exists, verify its commit and any required push completed first and that the spike record identifies its branch, commit and remote where applicable. If no WIP is retained, do not require WIP evidence. Preserve the spike as `paused`, its activity history, partial findings and any related new spec records explicitly selected for this delivery. Do not archive the spike, set `complete` or `committed`, create a finalisation archive, or include experimental commits in the record-delivery branch.

Create a distinct `spike/<spec-name>-<uuid>` progress-delivery branch from the exact `spike_base_commit` captured when the spike started or its WIP was rebased, not the WIP tip or a later target commit. This excludes all experimental commits even when the target advances; use a consistent compact UUID suffix and include only the selected spec record changes. On retry reuse the recorded branch instead of minting another. Inspect the index and worktrees before staging; preserve unrelated staged, unstaged and untracked work, and stop if the records cannot be separated safely. Do not automatically stash, discard, or overwrite work. Record enough progress delivery identity in the spike record to resume safely, including the branch and target and, once known, the PR reference; use existing status record extension fields, not a separate tracking store. Commit only the selected records. A follow-up commit may record a newly created PR reference; do not rewrite pushed commits.

Use the configured delivery model: for local branch delivery, merge the progress branch into the local target in the worktree that owns that branch; inspect `git worktree list --porcelain` and the owning worktree first. If it cannot be used safely, report the obstruction without switching or disturbing either worktree; for the upstream variant, also push the target; for direct upstream delivery, push the record commit; for branch-and-PR delivery, push the isolated record branch, create or update its PR and request auto-merge. For local-only Git, commit the records locally. Follow the project’s authority and branch policy, and do not silently merge a PR. If PR merge is pending, report it and leave the spike paused. On explicit retry, inspect the recorded branch, commit history and PR evidence to perform only the missing commit, push, PR, auto-merge, merge confirmation or synchronisation step; do not duplicate activity periods or commits. Report ambiguity instead of guessing. Before `activate` resumes WIP, ensure the progress record has reached the configured delivery target. Once a replacement WIP branch is safely committed, published if shared, and its identity is durably delivered, remove the superseded WIP refs; otherwise retain the old refs for hand-off and recovery.

## Local-only delivery

For a local-only target, generate its summary, perform completion and archive the delivery set with the same dependency and relationship cleanup as direct delivery, and commit the archival finalisation locally. Clear only the matching selector after that commit succeeds. Do not push or create PR evidence.

## Local branch delivery

Use this path only when project delivery policy explicitly selects local branch or local branch with upstream and names the target branch. Require the recorded delivery `branch` and implementation `commit`. For an active target, require the checkout to be on that recorded branch. For a resumed archived target, inspect the recorded branch and target before choosing the missing phase; do not infer branch identity from checkout order.

1. On the recorded delivery branch, form the eligible delivery set as for direct delivery: update matching dependencies and reciprocal sibling links, retain links within the set, generate summaries, set `complete` and `archived_at`, and archive the set as one recoverable mutation. Preserve `updated_at`; do not add PR-shaped `delivery.completion` or a finalisation commit hash to an archived record. At the complete event, remove only completed sidecars from the local registry and report retryable cleanup failures.
2. Before staging, inspect the archive and affected dependency or sibling relationship paths for existing staged changes. If any are staged, stop and let the user decide how to preserve or include them. Stage the archive, affected capability records and affected records. Before committing, inspect the index; if unrelated work is staged, stop and let the user decide whether to include or unstage it. Include other tracked work only if the user explicitly directs it, then commit the archival finalisation on the delivery branch. Switch to the configured local target and merge the recorded delivery branch using normal Git behaviour. If unrelated tracked work would be disturbed, stop and leave it untouched; the user chooses whether to include, stash or revert it. Do not automatically stash, discard or move work. If a merge conflicts, stop and leave Git's conflict state for the user to resolve or abort. Do not reset, force or automatically delete the delivery branch.
3. For local branch delivery, the successful merge is the final event: clear only the matching selector. For local branch with upstream, push the merged target to its configured upstream after the merge; clear only the matching selector after that push succeeds. If the push fails, report the failure and retain the selector.
4. On explicit resumption, inspect the recorded branch, the configured target and Git history to determine the first missing phase. If the archival finalisation has not yet been committed, resume its commit on the recorded branch. Once committed, identify the archival finalisation commit from that branch's history and confirm it descends from the recorded implementation commit. If an earlier merge conflict remains unresolved, stop for the user. If the finalisation commit is already an ancestor of the target, do not merge again; for the upstream variant re-check the configured upstream and retry only the missing push. If the merge is not complete, resume the missing archive commit, switch or merge only when the recorded branch and worktree state establish the correct phase. If the state is ambiguous or the delivery branch has advanced unexpectedly, stop and report it. Never rewrite the archive during resumption. Retry any incomplete local registry cleanup independently.

## Empty spike branch cleanup

On final completion of a spike, inspect its recorded local spike branch against its configured base. If it has no commits of its own and is not checked out, remove that local branch. Do not do this for a pause, an unmerged branch with unique commits, or a branch in use by a worktree; report any cleanup that cannot safely finish. Preserve retained WIP branches and do not delete remote refs except the superseded WIP refs handled above.

## Boundaries

- Never act when the current-phase branch guard fails; local-branch resumption on the configured target is permitted only after the recorded archival merge is established.
- Never discard staged or unstaged work. Local branch delivery follows the same user-directed handling of obstructing tracked work as PR delivery. If tracked changes prevent the exceptional recovery branch switch, stop and let the user decide how to preserve them; untracked files do not require preservation.
- For normal final delivery, do not merge a PR before its archival finalisation reaches that PR; request auto-merge instead. Paused spike progress delivery has no archival finalisation.
- Do not add a delivery-tracking store, notification service, polling loop, inferred branch relationship, automatic branch deletion outside the spike cleanup described above, mutable completion event, or completion commit SHA.
- A jointly delivered sidecar is completed with its parent; an independently delivered committed sidecar may be completed by name.

## Next

- `complete <spec-name>` — resume only the missing finalisation phase, including a local merge or upstream push, or synchronise after the relevant PR merges.
- `triage <spec-name>` — when external feedback arrives before archive finalisation.
