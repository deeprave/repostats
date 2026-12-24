---
specle_managed: true
specle_version: "1.0.0"
name: specle
specle_group: Reference
description: >-
  Describe the installed Specle workflow and skill inventory.
usage: >-
  Use when a user asks what Specle does, which skills are available, what a skill does, or where to begin.
---

# Describe Specle

Produce a read-only presentation of the installed Specle skill index and workflow. Do not update changes, context, source files, or the index.

## Workflow

1. Read the installed Specle skill-index resource. For a filesystem installation it is `<skills-location>/specle/index.json`; another provider, such as MCP, may expose the same logical resource by URI.
2. If the index is unavailable, explain that the installed Specle distribution must be initialised, updated, or indexed; do not scan arbitrary skill directories as a fallback.
3. Read each group's `name`, then each indexed skill's `name`, `description`, and `usage`.
4. For a named skill request such as `specle syncspecs`, locate that exact name in the index and read its installed `SKILL.md` through the same provider. Describe its purpose, invocation, supported modes and options from that guidance, including `preview` for `syncspecs`. Do not invoke the named skill or change state. If the name or guidance is unavailable, report that instead of guessing.
5. For the workflow overview, present the following Mermaid diagram alongside concise, grouped skill descriptions in index order. Use the host's scrolling or zoom controls when available; Mermaid source alone cannot guarantee those controls. Check the installed lifecycle guidance and declarations when explaining kind-specific paths; the diagram shows the normal change path and the review loop, not a universal route for every kind.

```mermaid
%%{init: {'flowchart': {'padding': 4}}}%%
flowchart TD
    findings[review-findings] --> triage[triage] --> triaged[triaged]
    triaged --> resolve[resolve]
    resolve -->|accepted changes| revise[revise] --> planned[planned]
    resolve -->|local review, no follow-up| approved[approved]
    resolve -->|committed, no follow-up| committed[committed]
    define[define] -->|create or refine| defined[defined]
    defined --> activate[activate] --> estimate[estimate] --> estimated[estimated]
    estimated -->|M/L/XL| design[design] --> designed[designed] --> tasks[tasks]
    estimated -->|S| tasks --> planned
    planned --> distil[distil] --> distilled[distilled]
    distilled --> build[build] --> building[building]
    building --> verify[verify] --> verified[verified]
    verified --> review[review]
    review -->|findings| findings
    review -->|pass| approved
    approved --> commit[commit] --> committed
    committed --> complete[complete] --> completed[complete]
    committed -->|feedback| triage
    classDef skill fill:#ffd6e7,stroke:#a52658,color:#351020,font-weight:bold,font-size:16px
    classDef status fill:#dbeafe,stroke:#4b79a8,color:#102a43,font-size:11px
    class define,activate,estimate,design,tasks,distil,build,verify,review,triage,resolve,revise,commit,complete skill
    class defined,estimated,designed,planned,distilled,building,verified,approved,committed,completed,findings,triaged status
```

For other navigation requests, use concise descriptions, include usage when the user asks which skill to choose or how one applies, and include both when useful. Do not describe a skill as a slash command or list skills absent from the index.

Keep the result concise: this is a navigation aid, not a replacement for reading the selected
skill before using it.
