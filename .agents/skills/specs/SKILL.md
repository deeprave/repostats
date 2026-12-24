---
specle_managed: true
specle_version: "1.0.0"
name: specs
specle_group: Coordination
description: >-
  List pending and active Specle specs with next stages.
usage: >-
  Use to inventory unfinished, selected, unselected, or dependent specs and report their recorded next steps; it never changes lifecycle state.
---

# Show specs

Produce a read-only inventory of actionable specs under `.specle/specs/`. Terminal archives are historical evidence, not pending delivery. Do not change
`.specle/current-change`, per-spec `status.json` files, spec files, or the working tree.

List readable spec records without applying naming validation. Show an existing uppercase name with status `invalid`, next action `reconcile`, and a diagnostic; retain its recorded details.

## Workflow

1. Read `.specle/current-change` when present and `.agents/policies/lifecycle.md` first, then any applicable steering override.
   Include the selected spec whenever its recorded lifecycle status is not terminal.
2. Enumerate immediate directories under `.specle/specs/`, ordered by their directory name, and read each `status.json`. Exclude a record already marked terminal from pending output unless it is explicit dependency context; terminal archival owns moving it out of the active location.
   Do not treat archived complete or cancelled records as pending work. An archived complete record's original PR is checked only by an explicitly invoked `complete`.
   Compare active and archived names exactly, without case folding. List an exact duplicate once with display status `duplicate`, next `reconcile`, and a diagnostic showing the locations. Do not treat either recorded status as authoritative.
3. For each spec, inspect `tasks.md` when present. Count Markdown task boxes at any indentation
   level:
   - no `tasks.md` — report its recorded lifecycle state when available, otherwise **defined**;
   - use checkbox counts only as progress; never infer lifecycle status or completion from them.
4. Report a compact table headed **Pending specs** with **Kind**, **Status**, **Spec**, **Size**,
   **Depends on**, **Progress**, and **Next** columns:
   - read `kind` from the matching status record;
   - display the spec's directory slug;
   - read the T-shirt size from `estimate.md` when present, otherwise display `—`;
   - read explicit dependencies from the target status record or an `## Dependencies`
     section in `estimate.md`, listing their short spec slugs, otherwise display `—`;
   - use the recorded lifecycle state as the status;
   - report checkbox progress only when `tasks.md` exists; and
   - derive the next skill from recorded lifecycle status, kind, selection, and applicable task context using `lifecycle.md`; unselected defined or planned bugfixes and refactors use `activate`.
5. Read the worktree-local `.specle/current-sidecars` registry under lifecycle policy. Identify valid registered sidecars as locally active independently of whether they are linked for delivery; report invalid, missing, archived, terminal, unreadable, or otherwise stale entries without modifying them. After the table, state the count and identify the locally selected spec and its recorded lifecycle status.
   If there are no pending entries, say so directly.

For a selected normal parent, also list only sidecars declared by the parent's own `relationships` entries with `delivery: "with-related-change"`. Show each named sidecar's declared kind, reciprocal-link validity, status, and next step. Report missing, mismatched, duplicate, or unready declarations rather than inferring sidecars from shared files, ordering, or worktree state.

Also include any terminal archived spec that is an explicit dependency of a pending spec, with `Next` shown
as `—`. Do not count that dependency-context row as pending work.

Task completion alone is not proof that an older spec was verified, reviewed, or committed. If the
user asks for a full audit, add a separate **Task-complete specs** section for omitted entries and
label them as requiring historical verification rather than calling them complete.

## Boundaries

- This is an inventory command, not a substitute for `verify`.
- Never activate, archive, edit, or delete a spec while listing it.
