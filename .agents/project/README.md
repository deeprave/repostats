# Project overlay: repostats

These documents are the authoritative, repository-specific facts for Specle's reusable skills. They are managed by the user after onboarding; refresh them with `onboard` when conventions drift, or edit them directly.

| Document | Covers |
| --- | --- |
| [product.md](product.md) | What `repostats` is, who it's for, durable constraints, intended direction |
| [tech.md](tech.md) | Language, toolchain, build/packaging, key dependencies, architecture, implementation conventions |
| [tracking.md](tracking.md) | Issue-tracker integration (none established) |
| [testing.md](testing.md) | Test frameworks, organisation, quality gates, pre-commit setup |
| [language.md](language.md) | Human language, spelling locale, accepted terminology exceptions |
| [security.md](security.md) | Secret/credential handling policy, planned secret scanning and `SECURITY.md` |
| [logging.md](logging.md) | Logging library, level/format resolution, destinations |
| [api-standards.md](api-standards.md) | Current and planned API surface (library API for a future Tauri consumer) |
| [review.md](review.md) | Review-finding presentation mode and automated-decision policy |
| [delivery.md](delivery.md) | Delivery model, branch/commit conventions, required checks, write authority |
| [delivery.json](delivery.json) | Machine-readable delivery model for `syncspecs` and related tooling |
| [automation.md](automation.md) | Workflow progression mode (decision-gated) |
| [context.md](context.md) | `.specle/context.json` hand-off maintenance policy |

For the broader subsystem architecture (not Specle-specific project policy), see [`.agents/project.md`](../project.md).
