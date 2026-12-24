---
specle_managed: true
specle_version: "1.1.0"
name: commit
specle_group: Integration
requires:
  - review
description: >-
  Deliver approved Specle work according to project policy.
usage: >-
  Use after local review approves a change, bugfix, or refactor, or after a spike investigation is ready for delivery, to perform its configured commit, push, and pull-request delivery actions.
lifecycle:
  accepts:
    - approved
    - spiking
    - paused
  transitions:
    - from:
        status: spiking
        kind: spike
      to:
        status: paused
        kind: spike
      next: complete
    - from:
        status: spiking
        kind: spike
      to:
        status: approved
        kind: spike
      next: commit
    - from: approved
      to: committed
      next: complete
    - from:
        status: approved
        kind: spike
      to:
        status: committed
        kind: spike
      next: complete
---

# Commit approved work

Prepare or perform delivery for an approved target. This skill distinguishes local approval from final external delivery.

## Workflow

Before applying or recording a lifecycle transition, consult this skill's `lifecycle` frontmatter declaration.

1. Read `.specle/current-change` when present, the selected target's `status.json`, `.agents/policies/{lifecycle,delivery,testing,context}.md`, applicable `.agents/steering/` overrides, and `.agents/project/{delivery,security,testing,context}.md`. Context remains optional and never blocks delivery.
2. Select the locally selected approved target by default, or the selected `spiking` spike for a user-directed progress pause or final delivery, or a selected `paused` spike to retry incomplete progress delivery. For a `spiking` or `paused` spike follow the special procedure below before the normal delivery steps. A non-selected ordinary target must be explicitly named, have `status: "approved"`, and must not replace `.specle/current-change`. Stop if delivery policy is missing or incomplete; direct the user to `onboard`.
3. For a change, bugfix, or refactor, read the target’s tasks and review evidence. For a spike, read its `spec.md`, `estimate.md`, `findings.json` and `outcome.md` and confirm that the investigation and experimental disposition are recorded; implementation tasks, verification and review are not applicable. For either, read its `delivery` field in `status.json` when present. Do not infer a delivery reference from a branch or pull request.
4. For a normal parent target, derive candidate sidecars only from its own `relationships` entries with `delivery: "with-related-change"`. Validate each candidate as an active bugfix or refactor with matching kind and exactly one reciprocal declaration. Include ready linked sidecars by default unless the user chooses separate delivery; leave unready or separately delivered linked work in place for completion to unlink if necessary. A committed sidecar included in this delivery must have matching delivery evidence. Do not audit which code the user chose to include or infer additional work. Run applicable project-required pre-delivery checks, including any configured secret check.
5. Explain the exact planned action and obtain explicit user authorisation before any external write. If authority or policy is absent, provide exact instructions and leave the target approved.
6. Immediately before recording each delivered member as `committed`, check `.agents/policies/context.md` for the new-delivery milestone. After recording the durable delivery evidence and transition, reconcile the milestone per member. A retry or update of the same delivery is not a new delivery. Apply the selected model:
   - **Local-only Git:** create the authorised local implementation commit, record its commit and applicable branch evidence with current Unix-second `updated_at` on the parent and each validated sidecar, and move every delivered member to `committed` for joint archive finalisation.
   - **Local branch / local branch with upstream:** require the configured delivery branch and verify the checkout matches it. Create the authorised implementation commit on that branch and record its branch and commit in each delivered record with current Unix-second `updated_at`, moving them to `committed`. Preserve existing correction loops on the same branch. Do not create, query or require a PR or push as part of this commit.
   - **Direct shared upstream:** create the authorised delivery-branch implementation commit and push it. Record its commit and applicable branch evidence with current Unix-second `updated_at` on every delivered member, then move them to `committed` for joint archive finalisation. Do not create `delivery.completion`; that object is branch-PR identity only.
   - **Branch and pull request:** create or update the approved branch delivery, push it, and create or update the reviewable change request. Record its delivery reference, head branch, target branch, current delivery event, and Unix-second `updated_at` in each delivered member's `status.json`, then move every delivered member to `committed`.
7. Preserve `.specle/current-change` whenever the selected target is non-selected. Report the delivery members, evidence recorded, and next delivery action. For branch-and-pull-request delivery, state: `Next: complete` to finalise on the existing PR, or `triage <spec-name>` to address external reviews.

When a local-only, local-branch or direct-delivery operation completes an included abbreviated sidecar, retain its relationship and delivery evidence in its own status before completion finalisation archives it.

## Spike progress and final delivery

For a `paused` spike, inspect its recorded WIP progress and Git history to identify any incomplete WIP commit or push. Retry only the missing authorised WIP step; preserve `paused`, `paused_at`, `resumed_at` and `spike_activity`, and never start another investigation period or create a duplicate commit. If the state is ambiguous, report it and stop. Once WIP is ready, use `complete <spec-name>` for the separate progress-record delivery and return.

For a `spiking` spike, establish whether the user requests a progress pause or final delivery. If unclear, ask; never infer completion from the presence of a Git commit. Preserve partial findings, outcome and open questions. Coordinate hand-off with the receiving contributor, recording enough context to avoid overlapping work without a locking system.

For a progress pause, keep experiments separate from Specle records. If experimental changes are retained as commits, use a distinct `spike-wip/<spec-name>-<uuid>` branch without a delivery PR. Use a consistent compact UUID suffix for new branches and record the actual identity; reuse the recorded branch on retry. With explicit direction, commit the selected experimental changes there and push that WIP branch first when sharing via an upstream; do not silently include unrelated files. Preserve the recorded `spike_base_commit` and record the WIP branch, commit and applicable remote in the spike’s `status.json` and outcome before `complete` commits and delivers the in-progress spec records, including any related new specs the user selects. Preserve any pre-existing staged, unstaged and untracked work; stop if it cannot be separated safely. Do not create a final-delivery PR, archive the spike or set status `committed` for this progress commit.

Set `paused_at` and `updated_at` to current Unix seconds and append one completed `spike_activity` entry with numeric `started_at` and `stopped_at`: the first starts at `activated_at`, later periods at the latest `resumed_at`. An entry may include the WIP branch and names of newly created specs. Set status `paused` and preserve the selected in-progress records for `complete`. Preserve existing history and timestamps. Resume with `activate` from a clean checkout using the configured delivery target and a fresh UUID-named WIP branch rebased from the recorded WIP. Retain the old WIP until the replacement identity is durably delivered in the spike record and published if shared. On partial failure, report which commits or pushes succeeded and resume missing steps without duplicating activity entries. After the WIP commit and any authorised push, report the paused state and invoke `complete <spec-name>` for record delivery when the user has authorised it; otherwise report it as the next step. Return without proceeding to final delivery.

For final delivery, after the user confirms the investigation is finished, ensure findings, outcome, and the experimental disposition are recorded, close the final activity period using the same start and stop rules, and set status `approved` with current Unix-second `updated_at`. Continue through the configured delivery model below. Stage and commit the investigation records separately from retained experimental work unless the user explicitly authorises including that work. If experiments were committed on a WIP branch, ensure those commits are not ancestors of the record-delivery branch unless explicitly authorised. Record the WIP branch, commit and remote where applicable so a retained branch remains discoverable without a PR. New specs produced by the spike may be delivered separately; preserve both outcomes when applicable.

## Boundaries

- Never make an external write without explicit user authorisation and applicable project policy.
- Never stage unrelated files or infer a branch, destination, pull-request format, or secret-scanning policy.
- Do not merge a pull request; `complete` owns final branch-and-pull-request delivery.
- Do not create a separate delivery record or depend on queued future schema work.

## Next

- `complete` — to archive a committed branch-and-pull-request delivery on its original PR and request auto-merge.
- `complete` — archive and finalise local-only, local-branch or direct-delivery work according to the configured model.
- `triage <spec-name>` — when external review feedback arrives for a committed target.
