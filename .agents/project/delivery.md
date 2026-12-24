# Delivery

## Model

Shared upstream, branch and pull request. Git has a shared upstream (`git@github.com:deeprave/repostats.git`, repository `deeprave/repostats` on GitHub), and work is delivered through a branch and a reviewable pull request.

- Target branch: `main`.
- Merge method: merge commit (plain merge, not squash). Squash merges are disabled at the repository level; rebase merges are permitted by the repository but merge commits are the convention actually used.
- Branch naming: prefix the branch with the Specle change `kind` where that maps cleanly — `bugfix/` for a bugfix, `refactor/` for a refactor. For `kind: change`, the prefix should reflect the change's actual substance rather than the generic kind: `feature/` for new functionality, `chore/` for cleanup/maintenance/sync work, `release/` for release changes. This mapping is not yet fully resolved in Specle itself (noted as a known rough edge); use judgement and prefer a clear, descriptive branch name over forcing an awkward prefix.
- Commit title and message format: Conventional Commits (`type: description` or `type(scope): description` — e.g. `fix:`, `feat:`, `chore:`, `test:`, `docs:`). This is the established convention from project history, not a tool-enforced rule (no commitlint or equivalent is configured).
- Required checks: none are configured as a branch-protection merge gate on `main` (confirmed via the GitHub API — no branch protection rule exists). The PR workflow (`.github/workflows/pr.yml`) runs `cargo check`/`cargo nextest run`/`cargo clippy -- -D warnings` across a stable (ubuntu/macos/windows) and beta (ubuntu/macos) matrix, plus CodeQL, but passing is not currently enforced by GitHub before merge.
- Secret scanning: GitGuardian is referenced in review-tooling context from past sessions but no secret-scanning CI step was found configured in this repository; see `security.md` for the separate, unimplemented "betterleaks" pre-commit plan.
- Pull-request format/template: no `PULL_REQUEST_TEMPLATE.md` file exists, but the PR description body follows a fixed, required structure (see below).
- Final delivery event: the pull request merging into `main` (via merge commit).

### Pull request description format

Crisp and concise. No bragging, no tagline, no "Co-authored"/attribution-style additions, no test statistics or verification notes. Exactly these sections, in this order:

- **Summary** — a quick summary of what the change is and attempts to do; the long-form version of the title.
- **Changes** — a concise description of what changed, without laborious detail (no file-by-file listing).
- **Impact** — what actually changes in terms of behaviour and capability.
- **Notes** — for reviewers; nothing else goes here.

## Review-comment authority

- Agents may respond to PR review comments with final triage decisions (post the decision as a comment reply).
- Agents do **not** resolve the corresponding comment/thread themselves; thread resolution is left to the user.

## Agent write authority

Agents have full authority within the normal Specle commit/complete lifecycle to push branches, open and update pull requests, and request auto-merge, without asking before each individual action. This does not extend to actions outside that lifecycle (e.g. force-pushing, merging without the normal flow, or acting on a repository/branch the current change doesn't own).
