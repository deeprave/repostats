# Review

- Presentation mode: one at a time. Each finding is presented individually (`<item>/<total-items> <severity> <description>`, Source, Analysis, Recommendation), per the package's default "one at a time" layout in `.agents/policies/review.md` — no project override of that layout.
- Severity scale: the package default, P1 (critical) through P6 (note only).
- Automated-decision policy: none. No finding class is applied automatically; every finding, regardless of severity, is presented for an explicit decision.
