# Shared Agent Workflow

This is the portable entrypoint for the repository's change-driven workflow. A repository-root `AGENTS.md` should direct agents here while retaining only genuinely local execution or tool instructions.

Specle initialisation installs reusable skills and policies and establishes root and shared agent entrypoints. Project steering and project guidance remain project-owned. The portable entrypoint and distributed inventories are source blueprints under `src/specle/blueprints/`.

## Start here

Skill operations assume the current directory is the worktree root; do not infer Specle paths from the Git repository location.

1. Read `.agents/project.md` for a project overview: what `repostats` is, its subsystem layout, and its intended direction. This is descriptive context, not a substitute for the `.agents/project/` overlay `onboard` establishes.
2. Read `.agents/policies/*.md`. These are reusable Specle policy: lifecycle, delivery, review, testing, external-input handling, reference material, and optional hand-off-context principles.
3. Read `.agents/steering/*.md` next. These are project-owned generic overrides.
4. If `.agents/project/README.md` is absent, prompt the user to run `onboard` before relying on project architecture, commands, security rules, API conventions, or tracker configuration.
5. If the project overlay exists, treat `.agents/project/*.md` as the authoritative project-specific facts. Read its README and only the documents relevant to the task.
6. Read the matching skill in `.agents/skills/` before performing a workflow stage.
7. For change work, read the selected change from `.specle/current-change` when it exists and use the target's `status.json` as the durable lifecycle record. A missing selector means no work is selected in this checkout.
8. Treat `.specle/context.json` as optional policy-controlled hand-off context. Ordinary maintenance is enabled unless project policy disables it; a reviewing agent that neither built nor participated in design may update it only with explicit project permission. It is never a prerequisite for a skill or a source of lifecycle facts.

## Workflow

Use the local skills in the following order for feature work:

`define` → `activate` → `estimate` → `design` → `tasks` → `distil` → `build` → `verify` → `review` → `commit` → `complete`.

Before activation, an explicitly named normal change may be estimated, designed, or given tasks without becoming current or continuing automatically. Tasks require a design for M/L/XL work; S-sized work may skip it. `activate` is the only operation that makes normal work current and begins the required estimate → design (for M/L/XL) → tasks → distil preparation chain before build.

A clean verification result is `verified`, not `complete`; a subsequent passing review makes the work `approved`. `commit` records the implementation commit and applicable delivery evidence and moves the work to `committed`; `complete` archive-finalises every delivery model. The configured final delivery event may occur later, such as the merge or upstream push for local branch delivery. After review findings, use `triage` to record decisions, then `resolve` to route accepted decisions; it uses `revise` for corrections to the selected change's requirements, design, or plan. Use `status` to orient current work and `specs` to inspect pending lifecycle state.

`cancel <spec-name>` is an explicit alternative for ending any active non-terminal change without delivery. It never infers the selected target, and it requires user-directed handling of dependencies and in-flight work before archiving the record as `cancelled`.

Alternative paths are `bugfix` for a bounded defect, `refactor` for behaviour-preserving work, and `define` followed by `activate` for a bounded spike investigation. `activate <spec-name>` prepares and commences a named bugfix or refactor without changing the local selection.

When each step ends, suggest the next step and any alternatives, if they exist. When the user explicitly says `next`, automatically invoke the previously suggested next step; do not require them to restate its command.

## Shell execution

In zsh shell snippets, do not use `path` as a variable name: it is the special array that backs `PATH`.

## Root bootstrap block

When adding this framework to a repository without a project overlay, add the following temporary block to the root `AGENTS.md` immediately after its pointer to this file. The `onboard` skill removes the marked block only after it has created and validated the overlay; the durable pointer to this file remains.

```md
<!-- agents-onboard:start -->

This repository has not yet established `.agents/project/` guidance. Use the `onboard` skill before feature work, then remove this marked bootstrap block.
<!-- agents-onboard:end -->
```
