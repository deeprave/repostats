# Logging

- Library: `flexi_logger`.
- Level is resolved from a CLI argument, then the `RUST_LOG` environment variable, defaulting to `warn`.
- Format is resolved from a CLI argument, then the `RUST_LOGFMT` environment variable, defaulting to `text`; `json` and an `extended` (colour-aware, target-including) format are also supported.
- Destination: standard output/error, consistent with a CLI tool — no log-shipping, aggregation, or service-style destination.

## PII / redaction / retention

Not applicable: `repostats` is a local CLI/library with no centralised log collection, so no PII-redaction or retention policy is established or currently needed.
