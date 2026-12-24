---
specle_version: "1.1.0"
specle_managed: true
---

# Hand-off context

`.specle/context.json` is an optional, ignored, worktree-local hand-off document. It gives a new agent useful, concise context to continue work between sessions, subagents, and reviewers: current focus, relevant decisions and reasoning, unresolved questions or blockers, and useful next steps, as well as material milestones, informal todos and directives. It is not a permanent record, lifecycle source, verification log, command log, diary, authoritative backlog, delivery artefact, or Git content.

## Project selection

Hand-off maintenance is enabled by default. A project may record its choices in `.agents/project/context.md`:

- whether to maintain `context.json` at all; and
- whether reviewing agents may update it.

When maintenance is disabled, agents do not create or update the document. A reviewing agent is one that neither built nor participated in the feature's design. Reviewing agents may always read it. They may write it only when the project policy explicitly allows review updates; an absent or unestablished choice does not grant that authority.

## Contents

The portable `context/1.0` shape sets `"$schema": "specle://schemas/context/1.0"`. For milestones and todos, use a non-empty human-readable local date-and-time string in `date_added`. Prefer local ISO 8601 with an explicit numeric offset, such as `2026-11-26T10:26:00+11:00`, because it remains clear between agents; this is guidance, not a workflow or schema gate.

All recognised entries may carry additional fields with values of any JSON type when they are useful to the hand-off.

- `todos` are short follow-ups with `date_added`, `subject`, optional `change`, and optional `detail`. Remove or mark one transferred when a defined change takes ownership; prune obsolete, completed, and irrelevant items.
- `directives` are current user-provided defaults, denials, or other instructions with `subject` and optional `detail`. They never override repository policy, durable change artefacts, or explicit current user instructions.
- `milestones` are additive, reverse-chronological records with `date_added`, `subject`, optional `change`, and optional `detail`. Keep roughly 8–12 recent, relevant milestones and prune older entries to prevent the list growing much beyond that; the number is guidance, not a strict limit. Other useful current context may use additional fields; update or remove stale information, preserve unrelated content, and avoid duplicating authoritative records or requiring empty fields.

## Lifecycle milestones

When maintenance is enabled, record milestones for first activation, an approved-to-committed transition establishing a new delivery, and each archive event. An agent responsible for such a transition checks this policy immediately before updating durable state, then records the milestone only after the event is evidenced. Skill invocation, unselected estimation, resumption, retry, a delivery update, or a paused spike progress delivery alone is not a new milestone. Record each member of a joint delivery independently.

First activation is evidenced by the first non-null `activated_at`; retain it across resumes. A delivery is evidenced by its recorded delivery reference and branch for a PR, or its initial delivery commit and branch for other models. Archive finalisation is evidenced by the archived terminal record and `archived_at` or `cancelled_at`. Record one archive milestone per spec and actual outcome. Describe the delivery state supported by evidence: archival on an open PR is awaiting merge, not completed delivery. Never infer a transition, delivery, merge, or completion from a skill name or fabricate missing evidence.

For lifecycle milestones, include optional `event_kind` (`activation`, `delivery`, or `archive`) and `event_id` fields alongside `change`. Use the first `activated_at` as activation identity; use the stable PR reference for PR delivery or the original delivery commit for non-PR delivery; and use terminal outcome plus its archive or cancellation timestamp for archival. Preserve an existing identity across delivery updates. Compare the same change, event kind, and event identity against retained milestones before appending. On a retry, reconcile an evidenced missing milestone without duplicating an existing one. Do not reconstruct pruned history; pruning means deduplication is limited to retained entries. For legacy entries without identity, compare available spec, event and evidence; if equivalence is ambiguous, report it instead of inventing an event or adding a possible duplicate.

Context is optional. If it is disabled, absent, malformed, unreadable, unwritable, or its event evidence is ambiguous, do not block the lifecycle operation or overwrite existing data. Report any failed or ambiguous maintenance and allow a later retry using durable evidence; never modify an immutable archive to repair context. Reviewers may update context only with the project permission above.

Read context at useful hand-off boundaries and refresh it only when project policy permits. Never commit, merge, or copy it between worktrees.
