# Security

## Current state

No credential, API-key, or secret-handling code exists in this repository today. It is a local git-analysis CLI/library with no network authentication flows; the one `reqwest` usage is routed through `gix-transport`'s HTTP client feature for git remote operations, not a general-purpose outbound API client.

## Established policy

- Never commit passwords or other secrets in code, including test code. Tests that need a password value use a runtime password-generator fixture that produces a fresh value at test time, rather than a hardcoded literal — this keeps tests correct and repeatable without depending on any specific committed password string.
- Secret scanning is planned for `.pre-commit-config.yaml` using a tool the project refers to as "betterleaks" (not independently verified by name/tooling details at onboarding time — confirm its exact identity/configuration before relying on it in automation).
- A GitHub-standard `SECURITY.md` (security policy / vulnerability-reporting statement) is planned but does not yet exist.

## Not yet established

- Any policy for the planned external-plugin loading work (`.specle/specs/implement-external-plugin-loading/`) around sandboxing, trust boundaries, or validating dynamically loaded plugin code before execution. This should be revisited once that work is designed.
- Formal application-security requirements beyond the secret-handling policy above.
