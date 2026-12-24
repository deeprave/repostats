---
specle_managed: true
specle_version: "1.1.0"
name: resolve
specle_group: Quality
requires:
  - triage
  - revise
  - bugfix
  - refactor
  - define
description: >-
  Dispatch accepted review decisions to follow-up workflows.
usage: >-
  Use only after triage has recorded decisions for all current findings; route accepted work without implementing it directly.
lifecycle:
  accepts:
    - triaged
    - approved
    - committed
  transitions:
    - from: triaged
      to: planned
      next: distil
    - from: triaged
      to: approved
      next: commit
    - from: triaged
      to: committed
      next: complete
  routes:
    - statuses:
        - committed
      kinds:
        - change
        - bugfix
        - refactor
      when:
        - review-actions-blocked
      priority: 0
      blocked: true
    - statuses:
        - approved
        - committed
      kinds:
        - change
        - bugfix
        - refactor
      when:
        - review-actions-pending
      priority: 1
---

# Resolve triaged review findings

Before applying or recording a lifecycle transition, consult this skill's `lifecycle` frontmatter declaration.

Dispatch recorded review decisions without revisiting the triage or silently implementing work outside the selected workflows.

## Workflow

1. Read `.specle/current-change` when present, the target `status.json`, `.agents/policies/{lifecycle,review}.md`, applicable `.agents/steering/` overrides, `.agents/project/{review,delivery}.md`, and the target's `review-findings.json`.
2. Select the target. Default to the locally selected normal change. A non-selected target must be explicitly named. A committed normal change, bugfix, or refactor never replaces `.specle/current-change`. Require a decision for every current finding. For an initial dispatch, require `status: "triaged"`; otherwise direct the user to `triage`. For a recorded pending change-request response or deferred `define` route after follow-up, allow reconciliation when the recorded follow-up is complete and the target has reached its applicable reviewed or committed state; preserve that state while completing the response. Dispatch a previously recorded deferred route only when its documented prerequisites are satisfied. Do not use reconciliation to introduce new decisions or bypass review or delivery.
3. When the triage target is a pull, merge, or other change request, consult `.agents/project/delivery.md` for the timing, response and thread-resolution choices. Treat response and resolution as independent actions. If configuration is missing, report it and do not assume permission. If project guidance requires a user decision about thread resolution, obtain it before resolving; declining resolution does not prevent an enabled response. For before-follow-up timing, perform the configured actions against the recorded decisions before dispatch. For after-follow-up timing, dispatch and reconcile the work first. Once applicable follow-up is complete, perform the enabled replies; if no follow-up is needed, reply after triage. Inspect the live thread before replying or resolving so retries do not duplicate actions. Do not persist thread IDs, reply URLs, response state, resolution state, or other per-thread delivery state in `review-findings.json`; it records review decisions and their follow-up outcomes only. Report failures so they can be retried.
4. Reconcile existing accepted or varied-action dispatches before dispatching new work. For each recorded resulting work item, determine whether it is complete, incomplete, or failed. Record completed outcomes and do not dispatch them again. When follow-up is incomplete or failed, preserve the downstream workflow's lifecycle state and the pending review scope; report that work item's next step and `resolve <target>` as the reconciliation step after it completes.
5. Identify accepted or varied findings without a completed dispatch. Group ordinary follow-up routes by their recorded route and process groups in P1–P6 order. Keep an independent `define` route pending until every other current finding is terminally no-action or has a completed follow-up. Do not reopen declined, skipped, deferred, duplicate, or completed-dispatch findings.
6. Dispatch each pending accepted or varied group according to its recorded route. Preserve whether its decision was `accept` or `vary`:
   - `revise` — revise the target normal change or explicitly named abbreviated target in place.
   - `prepare-bugfix` or `prepare-refactor` — invoke `define` with the matching `bugfix` or `refactor` kind to create an unselected sidecar at `defined`; this is the default for new bounded follow-up work. Do not activate or plan it unless explicitly requested.
   - `bugfix` or `refactor` with `execution: "execute"` — execute the selected abbreviated workflow only when the user decision or automatic policy explicitly authorises it.
   - `define` — only after every other current finding is settled, create the independent normal change as unselected `defined` work. Do not complete the origin: restore it to `approved` when it has only local review history or `committed` when it has a submitted delivery, then direct it to its own delivery step. Until then, leave the route pending and report the remaining work. A named non-selected target must preserve the unrelated local selection.
7. Update each dispatched finding in `review-findings.json` with its dispatch state, selected workflow, execution mode, resulting spec name when applicable, and any failure or deferred reason. Preserve all source history and decisions.
8. Let each downstream workflow own its lifecycle transition. Do not mark the originating review target complete merely because accepted or varied decisions were dispatched. A committed normal change with accepted or varied implementation work returns through build, verification, review, approval, and commit. When follow-up and any configured review actions are complete, for active targets whose findings are terminally no-action (`decline`, `skip`, `defer`, or `duplicate`) or have completed dispatched follow-up, record `review.status: "resolved"` with `findings: 0` and current Unix-second `updated_at`. Restore a previously committed target to `committed` and direct the user to `complete`; restore a locally reviewed target to `approved` and direct the user to `commit`. Only a target whose configured delivery outcome is already evidenced may become `complete`. Never change `.specle/current-change` for a named non-selected target. Report the terminal dispositions and every resulting work item.

## Resolution history

After reconciling every item in a review scope, and before the final lifecycle transition in step 8, append a compact entry to `resolutions` in `review-findings.json`. If a retry finds the same reconciled entry already present, do not append it again; proceed to the missing lifecycle transition. Use the recorded item decisions and dispatch states, not claims from external reviews. Record `outcome`, Unix-second `resolved_at`, contributing `source_ids`, scoped `item_ids`, and a `counts` object with `total`, `accepted`, `varied`, `no_action`, `dispatched`, `completed`, `pending`, and `failed`. Count declined, skipped, deferred, and duplicate decisions as `no_action`; count dispatches by their actual recorded state. Include pending or failed counts when reconciliation has established those states, without representing the follow-up as completed.

When an item outcome is known, record its concise agent-authored `outcome` from the reconciled decision and dispatch evidence. Preserve existing entries and all source, item, decision, dispatch, and unknown fields. An entry summarises its scope rather than replacing items. On retry, do not append a duplicate for the same scoped outcome and dispatch states; append a new entry when a later reconciliation produces a distinct final outcome.

## Boundaries

- Do not re-triage, alter decisions, or downgrade severity.
- Do not implement code, tests, or task steps directly; only the selected downstream workflow may do so.
- For a change-request triage target, perform only the review response and thread-resolution actions enabled by project delivery guidance. Do not make other external review or tracker writes.
- Do not dispatch a direct execution route without explicit recorded authorisation.

## Next

After explicit invocation and successful dispatch, read `.agents/project/automation.md`. In `decision-gated` mode, continue through the selected downstream local workflow with its explicit target name; never bypass a downstream preflight or delivery boundary.

- If a dispatched accepted or varied follow-up remains incomplete, follow its reported next step, then invoke `resolve <target>` to reconcile it.
- When Resolve completes the selected target, no lifecycle step remains.
