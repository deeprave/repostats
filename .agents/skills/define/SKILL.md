---
specle_managed: true
specle_version: "1.0.0"
name: define
specle_group: Planning
description: >-
  Create or refine evidence-led, unselected change, bugfix, refactor, or spike specs under `.specle/specs/`.
usage: >-
  Use to define a normal change, bugfix, refactor, or spike without activating or commencing it.
lifecycle:
  creates:
    - defined
---

# Define a spec

Create or refine a useful, evidence-led definition for a change, bugfix, refactor, or spike without selecting or commencing it. Default to `kind: change` when the kind is not specified; use the explicitly requested kind.

A spec name MUST begin and end with a letter or digit, be lowercase, and be Unicode NFC-normalised and consist of non-empty components of Unicode alphanumeric characters or Unicode combining marks, separated by single ASCII hyphens (`-`); leading, trailing, and repeated hyphens are invalid. The entire name MUST NOT be `CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, or `LPT1`–`LPT9`, case-insensitively. A new slug SHOULD be verb-led, for example `add-`, `create-`, or `refactor-`, but this is a recommendation rather than a validity requirement.

## Change independence

Specs are independent by default. A queued or future spec must not create a dependency through ordering, conceptual overlap, or anticipated functionality. Record a dependency only for an obvious, already-implemented technical prerequisite or an explicit user decision, and make it visible in the affected change artifacts and context. Constraints, features, expectations, and functionality from a future change must not constrain this change until that future change is implemented.

## Workflow

Before creating or recording lifecycle state, consult this skill's `lifecycle` frontmatter declaration.

1. Read the request, `.agents/policies/*.md`, relevant steering and project guidance, and available repository evidence: current `.specle/capability/` records, code, tests, documentation, configuration, and active and archived specs. When the user explicitly names an existing spec, also read its `status.json` and existing definition artifacts.
2. Separate established current behaviour, the requested outcome, affected boundaries, and implementation details that remain undecided. Check whether existing work already covers or partially overlaps the request. If it fully covers the request, report the evidence and stop without creating a duplicate change. For partial overlap, explain the boundary rather than silently duplicating, absorbing, or constraining either change.
3. Identify material uncertainty: a question whose answer would change scope, observable behaviour, compatibility, acceptance criteria, or change type. Ask focused questions only for that uncertainty, stating the decision each question unblocks and an evidence-based default when available. Do not ask for facts the evidence establishes.
4. Infer minor details only when they do not materially alter the request. Record them as assumptions or boundaries in the change artifacts.
5. For a normal change, draft substantive `requirements.md` and `spec.md`: explain the problem, expected behaviour, affected boundaries, and testable acceptance criteria. For a bugfix, write a concise `spec.md` describing the defect, expected and actual behaviour, reproduction when inferable, likely cause and fix approach, and regression evidence to establish. For a refactor, describe the current and target state, behavioural invariants, baseline evidence to establish, and approach. For a spike, write a readable `spec.md` stating the question to answer, or the discovery or clarification objective when there is no question; its scope, assumptions, any hypothesis to test, and likely risks. Preserve relevant evidence, assumptions and unresolved material questions.
6. Select a concise 2–4 word slug and inspect the matching active and archived paths. If neither exists, create a new definition. If the exact active spec exists, it may be refined only when its kind matches the requested kind, its status is `defined`, it has not been activated, and `.specle/current-change` does not select it. Stop for an archived, activated, selected, mismatched-kind, or non-`defined` matching spec; direct the user to its applicable lifecycle owner instead.
7. For a new definition, create `.specle/specs/<spec-slug>/` and write its `spec.md`; add `requirements.md` for a normal change. For an eligible existing definition, revise its applicable definition artifacts in place using the requested adjustments and current repository evidence.
8. For a new definition, add versioned `status.json` with `"$schema": "specle://schemas/change-status/1.0"`, `kind` set to the requested `change`, `bugfix`, `refactor`, or `spike`, `status: "defined"`, `created_at` set to current Unix seconds as a JSON number, `activated_at: null`, empty progress, verification/review both `not-run` (or both `not-applicable` for a spike), `delivery: null`, and empty `relationships` and `dependencies`. For an existing definition, preserve its lifecycle state, `created_at`, and all other durable fields; update only `updated_at`. In either case, do not select it in `.specle/current-change`, register it in `.specle/current-sidecars`, establish concurrent-delivery links, create a task plan, advance it to `planned`, or commence implementation. Later named activation prepares missing prerequisites and begins the appropriate workflow. For a spike, invoke `estimate <spec-name>` to record its S/M/L/XL research effort while it remains unselected and `defined`. A spike has no task plan; its findings and outcome are produced during investigation, not definition.
9. Present a concise definition summary covering the problem, intended outcome, scope, boundaries, assumptions or unresolved material questions, and verification direction. State whether the spec was newly defined or refined. Neither outcome requires confirmation or implies that the user must activate it next.

If the user identifies a spike as the source of this spec, record the spike’s stable name in the new spec. If the spike remains active and its findings exist, also record the resulting spec’s stable name in `outcome_change`; never rewrite an archived spike.

Do not replace an unfinished local selection in `.specle/current-change`.

## Next

- `activate <spec-name>` — explicitly commence the defined spec.
