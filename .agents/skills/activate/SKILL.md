---
specle_managed: true
specle_version: "1.1.0"
name: activate
specle_group: Planning
requires:
  - explain
  - estimate
  - design
  - distil
  - tasks
  - build
  - bugfix
  - refactor
description: >-
  Commence a named change using the workflow appropriate to its kind.
usage: >-
  Use with a named normal change, spike, bugfix, or refactor to begin or resume its applicable workflow.
lifecycle:
  accepts:
    - distilled
    - defined
    - estimated
    - designed
    - planned
    - paused
  transitions:
    - from:
        status: defined
        kind: spike
      to:
        status: spiking
        kind: spike
      next: commit
    - from:
        status: paused
        kind: spike
      to:
        status: spiking
        kind: spike
      next: commit
    - from:
        status: defined
        kind: change
      to:
        status: defined
        kind: change
      next: estimate
    - from:
        status: defined
        kind: bugfix
      to:
        status: planned
        kind: bugfix
      next: distil
    - from:
        status: defined
        kind: refactor
      to:
        status: planned
        kind: refactor
      next: distil
    - from:
        status: planned
        kind: bugfix
      to:
        status: planned
        kind: bugfix
      next: distil
    - from:
        status: planned
        kind: refactor
      to:
        status: planned
        kind: refactor
      next: distil
  routes:
    - statuses:
        - defined
        - estimated
        - designed
        - planned
        - distilled
      kinds:
        - change
      when:
        - unselected
      priority: 10
    - statuses:
        - defined
        - planned
        - distilled
      kinds:
        - bugfix
        - refactor
      when:
        - unselected
      priority: 10
    - statuses:
        - defined
      kinds:
        - spike
      when:
        - always
      priority: 10
---

# Activate a change

Commence an explicitly named change using the route for its kind. Normal changes and spikes are selected; bugfixes and refactors remain non-selected.

## Workflow

Before applying or recording a lifecycle transition, consult this skill's `lifecycle` frontmatter declaration.

1. Read `.specle/current-change` when present, the named active directory under `.specle/specs/`, its `status.json`, `.agents/policies/{lifecycle,context}.md`, and applicable `.agents/project/context.md`. Context remains optional and never blocks activation.
2. Require an explicit active directory with that exact name. A normal change may be activated from `defined`, `estimated`, `designed`, `planned`, or `distilled`; a spike may be activated from `defined` or resumed from `paused`; a `spiking` spike is already active and continues without another activation; a bugfix or refactor may be activated from `defined`, `planned`, or `distilled`. Reject archived, missing, terminal, ineligible, and unsupported kinds with a clear diagnostic.
3. For a spike, first offer the isolated worktree option described below and apply the user’s choice. Before modifying the spike record or selecting it, require the chosen worktree to be completely clean: no staged, unstaged or untracked files. If it is not clean, report the work and stop; never stash, discard or move it automatically. This clean-worktree requirement applies only to spikes. For a normal change or spike, check `.specle/current-change` in the worktree where the work will be performed. If it selects another change that is not terminal, stop and ask the user to resolve it; never replace that local selection implicitly. An archived complete record with pending delivery finalisation remains resumable through `complete` and blocks replacement. An archived cancelled record is terminal and may be replaced. When the chosen worktree is separate, preserve the original worktree’s selector.
4. Before recording first activation, check the lifecycle milestone guidance in `.agents/policies/context.md`; after the durable activation update, reconcile the milestone using `activated_at`. Do not record another milestone on resume. For a normal change, write only the selected name and trailing newline to ignored `.specle/current-change` in the worktree where the work will be performed. Set `activated_at` to current Unix seconds as a JSON number when it is `null`, retain the first activation timestamp on later resumes, and write `updated_at` in the same status update. When activating a `kind: change` target, set the current chat title to the spec name if the host provides that capability; if unavailable or it fails, continue activation. For a spike, defer selector and tracked status writes until the investigation preparation below completes its branch and rebase operations. Activation is the sole selector writer except for complete's matching post-merge or post-push cleanup and cancel's matching terminal cleanup. Do not rename the chat for a spike, bugfix, or refactor.
5. For a normal change, invoke `explain` with `<spec-name>` after selection. Present the recorded purpose, scope, constraints, available planning artifacts, lifecycle state, and the next preparation action, then request confirmation. Stop and wait for confirmation before automatic pre-build planning. This does not replace Build’s later implementation-alignment confirmation.
6. For a named bugfix or refactor, preserve `.specle/current-change` even when absent. Read the abbreviated `spec.md` and any existing `tasks.md`. Reuse completed preparation, including for an already `distilled` sidecar; revisit preparation when the spec or design has changed. When preparation is needed, invoke the owning `bugfix` or `refactor` with the internal preparation-only hand-off to complete prerequisites and return here; if an already distilled sidecar needs preparation revisited, return it to `planned` first. On failure stop without marking the target ready. Once ready, check the first-activation milestone guidance immediately before updating the record. Set `activated_at` to current Unix seconds only if null, retain it on resume, set the record to `planned` if needed unless already `distilled`, and update `updated_at`. After the durable update, reconcile the activation milestone. Register the sidecar in the worktree-local registry as specified by lifecycle policy. If a normal change is selected, automatically link the pair using the procedure below before proceeding; then invoke `distil <spec-name>` if not already distilled, followed by `build <spec-name>` and return. Do not audit, stash, or move the user’s work.
7. For a spike, follow the investigation procedure below and return; do not invoke `build`.
8. For a normal change, inspect the worktree-local sidecar registry. For each valid unlinked active sidecar, automatically link the pair using the procedure below before continuing. Report stale entries and do not infer activity from other worktrees or queued records.
9. For a normal change, after the confirmation in step 5, reuse completed preparation unless its spec or design has changed and preparation needs revisiting. A pre-build revision resets the record to `defined`; treat every planning artifact as requiring reconciliation and re-run the preparation chain rather than treating existing files as complete. Validate the preparation chain in order, then immediately invoke the first missing or affected stage with the selected spec name:
   - no `estimate.md` — `estimate`;
   - no `design.md` and estimate is M/L/XL — `design`;
   - no `tasks.md` — `tasks`;
   - required artifacts exist — retain `distilled` or set `status` to `planned`, invoke `distil` if not already distilled, then invoke `build`.
     S-sized normal changes skip design; M/L/XL changes require design before tasks and distillation. If the estimate is missing or unclear, resolve it before proceeding.
     Activation deliberately commences the selected change and invokes this stage after the early explanation confirmation regardless of manual or decision-gated progression policy. `build` retains its separate confirmation boundary before implementation.

## Spike worktree option

Use the `syncspecs` skill in preview mode for `<spec-name>` to show uncommitted inventory changes relevant to this spike before checking its committed-target prerequisite. Treat this read-only output as a signal, not proof that the definition is committed or present on the target; verify that separately. If the dry run is unavailable, report it and continue the existing prerequisite check. Recommend a separate Git worktree to isolate spike experiments from the existing worktree’s staged, unstaged and untracked work. The user may choose the current worktree instead; do not stash or move their existing work. For a separate worktree, determine the project’s configured main or delivery target branch from its delivery guidance. Compare the existing spike definition and its tracked and untracked changes with that branch using Git evidence to establish that the required definition is committed and merged into it. If the branch is unavailable, the definition is missing or differs, or the check cannot establish the prerequisite, explain what is missing and ask whether to continue. Wait for the user’s decision. A decision to continue does not make missing files available: agree on a workable existing-record route with the user before proceeding, such as working in the current worktree or explicitly transferring the definition, and do not silently copy or recreate it.

When the prerequisite is satisfied, create a `spike/<spec-name>-<uuid>` branch from the configured delivery target and use the clean chosen worktree; a separate worktree is recommended. Use a consistent compact UUID suffix and record the actual branch name. Do not require routine local or remote collision checks for UUID names. Operate on the existing spike record in that worktree, write its worktree-local selector there, and preserve the original worktree and its selection. If creation fails or the target branch, path or branch name conflicts, report the obstruction without overwriting or stashing work. Do not assume a separate agent session exists or launch one without the user’s request.

## Investigate a spike

Read the existing `spec.md` and `status.json`. If `estimate.md` is missing, invoke `estimate <spec-name>` and use its S/M/L/XL research budget. Start a new investigation from the clean configured delivery target; do not create or retain a baseline snapshot. For local-only and local-branch delivery use the configured local default branch, which need not be named `main` and need not have an upstream. For upstream delivery use the configured upstream target. On paused resumption, update the target reference where applicable and verify the paused progress records, findings, activity history and WIP reference have reached it. If delivery is pending or the record is absent or stale, report it and stop; use `complete <spec-name>` to finish progress delivery. If there is no recorded WIP, resume from that target without rebasing.

Before creating or rebasing the WIP branch, capture the exact current configured target commit hash. For recorded WIP, create a new `spike-wip/<spec-name>-<uuid>` branch from the recorded WIP commit and rebase the new branch onto that captured commit. Perform the branch switch and rebase before any tracked record or lifecycle timestamp writes. If conflicts arise, stop and allow resolution before continuing. Do not force-push over a shared WIP branch. Retain the old WIP branch while the durable spike record still refers to it; do not write the replacement branch and commit into the record until authoritative record synchronisation has finished. When the replacement is safely committed, published if shared, and its identity is durably delivered in the spike record, remove the superseded old local and remote WIP refs as applicable. If a step fails, preserve both references and report how to retry. This may defer cleanup until the next pause or final delivery; never delete the branch referenced by the last delivered record. Because the identity update itself may advance the delivery target after rebasing WIP, read the latest authoritative spike record and inventory from the target and synchronise the clean WIP worktree’s `.specle/specs/` and `.specle/archive/` records before setting the spike to `spiking`. Verify first that WIP commits do not modify those record paths; stop on conflicting or uncommitted record edits rather than overwriting them.

After branch operations and record synchronisation, check the first-activation milestone guidance immediately before the status update. Re-read the authoritative spike record, record the replacement WIP branch and commit if any, and set `spike_base_commit` to the exact target hash used for the rebase (or the initial target hash when starting without WIP). Write the selected name and trailing newline to the chosen worktree’s ignored `.specle/current-change`. Set `activated_at` only if null; on resuming `paused`, preserve the activity history and set `resumed_at` to current Unix seconds. Set the spike to `spiking` with current Unix-second `updated_at`. After the durable status update, reconcile first activation using the recorded `activated_at`; a resume is not a new activation. Conduct a bounded, conversational investigation of the brief. Experimental changes are permitted, but the spike is not a production implementation and has no build phase.

On resume, read and preserve existing partial findings, outcome and open questions; incorporate them rather than replacing prior results. Record evidence, findings and recommendations in `findings.json` with `"$schema": "specle://schemas/findings/1.0"`, `findings` and `recommendations` arrays, an `outcome` string, and `outcome_change` containing a resulting spec name or null. Write `outcome.md` in prose summarising the original brief, investigation, findings, recommendations and outcome. The status record is the sole lifecycle authority.

Identify experimental work from the clean starting checkout and the recorded WIP, and explain its relationship to the findings. Exclude the spike’s own Specle record-keeping updates (including status, estimate, findings and outcome) from experimental changes. Those records are delivered through `commit` and `complete`. When experimental changes are present, ask the user to choose whether to keep them, stash them, or restore the affected files before completion. Do not stash or restore without explicit direction. Preserve pre-existing tracked and untracked work; if the requested disposition cannot safely distinguish it from experiments, explain and ask the user how to proceed. Record the chosen disposition and any retained experimental work in `outcome.md`. If there are no experimental changes, explicitly record that clean result in `outcome.md`; no keep, stash or restore choice is needed. Once the disposition is settled and findings and outcome are recorded, leave the spike `spiking` and offer `commit` for a progress pause or final delivery. The user decides whether the investigation is finished; `commit` records final approval. Verification and review remain `not-applicable`. Do not perform delivery without the user’s explicit authorisation. If the user directs that changes remain, account for them in the outcome.

## Link concurrent work

For each eligible concurrently active parent/sidecar pair, automatically establish its reciprocal joint-delivery relationship without a prompt. Re-read both status records, validate kinds and existing relationships, and update the pair in a recoverable way as required by lifecycle policy. A matching pair is a no-op; report conflicts without overwriting or leaving half a pair. Do not audit which code the user includes in a delivery or automatically stash or move work. Completion determines whether links remain after together or separate delivery.

## Local sidecar stop

When the user explicitly asks to stop local work on a named sidecar, remove only that name from the worktree-local registry under lifecycle policy. This is not cancellation: preserve its durable status, relationships, selection, and files. A later activation or named build registers it again.

## Boundaries

- `define` creates planning artifacts only and does not write `.specle/current-change`.
- Do not commit or make external writes. Experimental spike work is handled as described above.
- Preserve all unrelated changes and status records.

## Next

- The next planning or build stage is invoked by activation.
