---
specle_managed: true
specle_version: "1.0.0"
name: session
specle_group: Coordination
description: >-
  Start, list, and clean up independent spec worktrees and sessions.
usage: >-
  Use session new <spec-name>, session list, or session clean <spec-name> for independent work without displacing the current session.
---

# Manage independent spec sessions

Use `session new <spec-name>` for a separate user-accessible session on its own branch and worktree, `session list` for known sessions, and `session clean <spec-name>` to remove a disposed, safely removable worktree. The current session, checkout, selector, and existing staged, unstaged and untracked work remain untouched. A subagent or worktree attached to the current session is not a separate user-accessible session.

Read `.agents/policies/{lifecycle,delivery}.md`, `.agents/project/delivery.md`, and `.agents/project/delivery.json`. Check the active host's available tools and project instructions; do not assume that another client exposes the current host's APIs. Obtain data using the host's available interfaces rather than guessing identifiers, paths or states.

## Shared registry

The shared local registry lives in `.specle/sessions.json` in the repository's main worktree, not the current linked worktree. Its stable `.specle/sessions.lock` is distinct from the registry. Both files must be ignored. `specle init` and `specle update` establish the ignore rules; if the registry interface reports missing rules or an unavailable main worktree, report the issue and stop before the affected registry operation.

Use `specle session list` for the recorded associations. Use `specle session register --spec <name> --branch <branch> --worktree <absolute-path> --client <client> --state <pending|ready> [--session-id <id>] [--host-id <id>]` to register or refresh an association, and `specle session remove --worktree <absolute-path> --revision <revision>` only after the cleanup described below. The registry interface owns the cross-process lock and atomic read–modify–write; do not edit the registry directly. A record is an association, not proof of a live conversation. Preserve and report any session or branch already created if registration fails.

## New session

1. Require an explicit valid spec name and resolve its kind and state. Read the project delivery model, base branch and branch naming convention. Determine the exact intended branch from the spec name and policy; do not replace the current selection or activate the target here.
2. Establish the current configured base commit. For an upstream model, refresh the configured remote's target reference without switching the current checkout; for local delivery use its configured local target. Inspect the committed base with Git to confirm the named `.specle/specs/<name>/spec.md` exists there. Compare the local spec definition and requirements, when present, against the base, including untracked files. If the definition is missing, uncommitted, unmerged or differs from the base, explain which definition the new session would see and stop; suggest synchronizing or otherwise delivering it. The user may explicitly choose to proceed with the existing base definition. Do not copy, commit, stash or migrate local work silently.
3. Check the exact intended branch and existing worktrees. If a branch or worktree already exists, report it and obtain the user's direction before reusing it or choosing an alternative. Do not reset, overwrite or force-delete anything. Check whether the current host can create a separate interactive session on the verified branch in its own worktree before making partial changes; if not, use the manual route below.
4. When the host can target an existing branch but cannot specify both a new branch and its base, create the intended branch at the verified base without checking it out. Request a separate host session on that branch in a new worktree. Pass the spec name and a concise prompt to inspect its state and await the user's direction; do not silently activate, implement or deliver. Report the returned session identity, branch, base and worktree when available. A pending response is not a ready session; do not use a pending client identifier as a ready thread identifier.
5. Once the worktree and association are known, register them using the shared registry interface, preserving host-provided session and host identifiers when available. If a ready host response omits the worktree path, inspect Git's worktree inventory for the exact verified branch and register only a uniquely established path; otherwise report that the association could not be recorded. If creation remains pending or fails, report the actual state and any branch or worktree already created; do not claim success or delete those resources. If the session is created but registration fails, report the actual session and failure for recovery.

## List sessions

Read the registry without modifying it and inspect `git worktree list --porcelain -z`. Where the active host exposes session enumeration, obtain its sessions and use the host's project context to identify sessions for this repository; follow pagination when available. Present known spec, client, session identity, branch and worktree; label recorded `pending` or `ready` as creation state, not current activity. Show title or live state only when the relevant host establishes it. If the host does not establish a session's project or association, do not claim that it belongs to this project. Check the registered checkout path exists as well as whether it appears in Git's inventory; report a missing path, unregistered worktree, or checkout no longer on its recorded branch as unavailable or mismatched. Do not infer that a conversation has ended merely from a worktree or registry entry. If a host cannot enumerate sessions or a field is unavailable, say so and identify its manual session view. Sessions created outside this skill need not be registered.

## Clean a worktree

Require an explicit spec name and locate its registry association. If more than one association matches, ask the user to identify the intended worktree. Inspect Git's worktree list and the configured delivery target. For an existing registered checkout, compare its actual checked-out branch with the recorded branch; if they differ or the checkout is detached, report the mismatch and stop. Treat a branch as disposed only when the branch no longer exists or its work has been merged into the configured delivery target; report an unmerged branch and stop. Never remove the current or main worktree, a locked worktree, or a checkout with staged, unstaged, untracked or ignored work that would be lost. Inspect the worktree with Git before removal and require it to be clean. If the host reports that a session still uses the checkout, ask the user to address it first; missing host activity data is not evidence that a conversation ended.

Before removal, retain the revision from the inspected registry association. For a safely removable checkout, use `git worktree remove <path>` without force. Only after successful removal, remove the association with `specle session remove --worktree <path> --revision <inspected-revision>`. If the association changed in the meantime, preserve it and report the conflict. If the checkout is already missing or unregistered, report the stale association and remove only the inspected revision when the user explicitly requests cleanup. If the association has no revision, report that it must be refreshed before removal. If Git removal or registry update fails, report the actual state and leave remaining work recoverable. Never delete a branch, remote ref, conversation or unrelated registry entry.

## Host-specific hand-off

- **Codex desktop:** when its project and thread tools are available, use `list_projects` to identify the Git project and `create_thread` with a worktree environment targeting the verified branch. `create_thread` creates a separate user-visible task only for an explicit new-session request. It may return a pending client identifier or ready thread and host identifiers; preserve the distinction. Use `list_threads` for host-visible sessions when available, without inventing worktree or spec associations not returned by the host.
- **Claude Code:** separate sessions can run in separate worktree directories. If no agent-callable session creation is available, explain how the user can create a worktree at the verified base and launch Claude in a separate terminal. See [Claude Code session guidance](https://code.claude.com/docs/en/how-claude-code-works).
- **Cursor:** when an agent-callable independent-session operation is unavailable, direct the user to its Agents Window and worktree workflow. See [Cursor worktrees](https://cursor.com/changelog/04-24-26).
- **Antigravity:** when no suitable agent-callable operation is available, direct the user to create a new conversation using new-worktree mode. See [Antigravity projects](https://antigravity.google/docs/projects?platform=mac).

For any host without an operation that fulfils the requested session, branch and worktree, explain the missing capability and give concrete manual steps. Do not create a partial branch or worktree solely as a fallback unless the user requests it, and do not claim a session exists until it does.

## Boundaries

- This skill does not stop, archive, delete or kill a client session, and does not delete branches or remote refs.
- Never copy worktree-local context, selectors, or uncommitted work to the new worktree.
- Never treat Git worktree presence as proof that a client session is alive.
