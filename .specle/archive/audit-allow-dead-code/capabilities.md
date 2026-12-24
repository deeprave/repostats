## Added

### dead-code-audit

Added all requirements from `requirements.md` in this record to `.specle/capability/dead-code-audit.md`:

- Dead-code allowances require explicit justification
- Speculative API surface must not survive by default
- Dead-code audit preserves repository validation health

Outcome: most allowances across `core`, `notifications`, `plugin`, and `queue` were removed; remaining allowances were narrowed to scanner/checkout-manager test-support helpers (handed to the follow-up `restrict-scanner-test-api` work) and one `core::styles` generated-enum case.
