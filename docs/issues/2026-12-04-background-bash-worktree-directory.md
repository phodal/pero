---
kind: issue
status: resolved
date: 2026-12-04
github_issue: 306
github_state: closed
github_url: https://github.com/phodal/pero/issues/306
pull_request: https://github.com/phodal/pero/pull/308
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

[PR #308](https://github.com/phodal/pero/pull/308) merged as `3840da3e8`.
Local Harness race tests passed with Python 3.12, all 42 Bazel test targets
passed, and the focused regression passed ten race runs. The
[PR CI run](https://github.com/phodal/pero/actions/runs/47320129811) passed on
`d14431681`.
