---
specle_managed: true
specle_version: "1.0.0"
name: estimate
specle_group: Planning
description: >-
  Estimate Specle work complexity and planning depth.
usage: >-
  Use before implementation to size an active change and decide whether design is warranted; it is advisory and performs no implementation.
lifecycle:
  accepts:
    - planned
    - defined
    - spiking
  transitions:
    - from: planned
      to: planned
      next: distil
    - from:
        status: defined
        kind: change
      to:
        status: estimated
        kind: change
      next: design
  routes:
    - statuses:
        - defined
      kinds:
        - change
      when:
        - selected
      priority: 20
    - statuses:
        - planned
      kinds:
        - change
      when:
        - selected
        - estimate-missing
      priority: 20
---

# Estimate complexity

Provide an advisory complexity assessment for the current (or described) work. This does not block
anything.

## Change independence

Specs are independent by default. A queued or future spec must not create a dependency through ordering, conceptual overlap, or anticipated functionality. Record a dependency only for an obvious, already-implemented technical prerequisite or an explicit user decision, and make it visible in the estimate and affected change artifacts. Constraints, features, expectations, and functionality from a future change must not constrain this change until that future change is implemented.

## Workflow

Before applying or recording a lifecycle transition, consult this skill's `lifecycle` frontmatter declaration. A selected normal change recorded as `planned` may return to this skill only when its estimate is missing or invalid; retain existing work and do not infer completion.

1. Read `.specle/current-change` when present and the target's `status.json`. Default to the selected normal change. A named unselected normal change or spike is valid for advisory estimation only; it must remain unselected. A spike may be estimated at `defined` or `spiking`.
2. Read `requirements.md` (or `spec.md`) thoroughly.
3. Read the relevant authoritative `.agents/project/` documents and the codebase to understand the
   current state, project constraints, and blast radius.
4. Skim relevant archived specs under `.specle/archive/` for similar efforts.
5. Read `.agents/policies/lifecycle.md` and any applicable `.agents/steering/` override before recording state.

## Output

Write `estimate.md` in the spec folder with the following. For a spike, size the bounded investigation effort, not a delivery estimate or deadline; describe the research scope and risks rather than implementation file and task counts:

- **T-shirt size**: S / M / L / XL
- **Breakdown**: for a normal change, new files (~N), modified files (~N), estimated tasks (~N), and key risks; for a spike, research scope, effort and risks.
- **Confidence**: High / Medium / Low
- **Recommendation**: for a normal change, describe planning risks and any reason to split the work; S-sized work proceeds to tasks and M/L/XL to design. For a spike, describe the bounded investigation and research risks.
- **Similar past work**: reference relevant memory/changes.

If estimating the selected normal change, preserve `planned` when repairing a missing or invalid estimate for an already planned target; otherwise set its lifecycle status to `estimated`. Write `updated_at` as current Unix seconds. For a spike, retain its existing `defined` or `spiking` status and update `updated_at`; never advance it through normal planning states. A named unselected
estimate records only that change's artifact; it does not change `.specle/current-change`.

## Next

When invoked by `distil` for preparation only, return to `distil` after this stage without automatically invoking another skill.

After estimating a spike, return to the invoking `activate` workflow if activation requested the estimate; otherwise report `activate <spec-name>` as its next action. After repairing a planned change’s estimate, ask the lifecycle graph for its next action and follow the project automation guidance without advancing the recorded status. For an initial estimate, after recording a successful estimate for the selected normal change, read `.agents/project/automation.md`. In `decision-gated` mode, invoke `tasks <spec-name>` for S-sized work or `design <spec-name>` for M/L/XL work; otherwise report it and wait. For a named unselected change, stop and report `activate <spec-name>` regardless of progression policy.

- `tasks` for S-sized work, or `design` for M/L/XL work.
