---
kind: issue
status: open
date: 2026-12-04
github_issue: 306
github_state: open
github_url: https://github.com/phodal/pero/issues/306
---

# Background Bash restores an obsolete working directory after a worktree switch

A Bash command can finish after the root Session enters or exits a retained
worktree. Its directory observation currently replaces the interactive Bash
directory even though the Session has selected a newer workspace. The next
Bash command with an implicit working directory can then operate in the
previous workspace.

Each directory observation belongs to the Session directory selection used
when the command started. A later selection discards that observation, including
when the Session returns to its original path. The background process keeps
its original directory, result and output. An ordinary background directory
change still takes effect while its selection remains current.

## Verification

The test holds the Bash process in its original workspace until the Session
finishes switching directories. It then retrieves the completed task and asks
the next Bash command to report its directory. On the original revision the
ordinary background directory change passed and all three transition cases
failed. With the fix, the ordinary case, enter, exit and return to the original
path pass.
