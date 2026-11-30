---
kind: verification_report
date: 2026-11-30
---

# Campaign and Paper runtime verification

The [Campaign CI failure](https://github.com/phodal/pero/actions/runs/46286406393/job/141419929377)
timed out after the test collapsed the first round’s evidence and clicked Approve.
The failure screenshot still showed the waiting gate, with Approve 264 pixels
above its expanded position. The test now observes both the collapsed state
and its new bounds before clicking. The existing gate, solver count, decision
receipt and reopen assertions still run.

The [runtime CI failure](https://github.com/phodal/pero/actions/runs/46335402812/job/141574534086)
included Paper settlement tests whose join deadline was shorter than the
acquisition deadline. They now wait for the acquisition’s bounded teardown and
close the owners before cleaning the test store. A separate fault injection
reproduced a user-visible bug: after a terminal write failed, the owner was gone
but status stayed running. PDF and source now report interruption, preserve the
original receipt, and admit an explicit retry without requiring a restart.

The same CI log also showed one Host Automation timeout after a scheduled ACP
turn completed. A matching prompt digest identifies the scheduled fixture. The
log does not identify the missing event. Five consecutive runs of the rebuilt
Host with SQLite and fixture ACP passed locally, and the [later main push CI](https://github.com/phodal/pero/actions/runs/46338637676)
passed. This timeout remains unclassified.

On `11976ca60` with the local changes, macOS Electron, Temporal, PostgreSQL,
and a Rust Worker completed both locked PyBaMM solves. Electron reopened the
same approval receipt, and Go replayed the retained Workflow history. The
loopback PostgreSQL tests also passed for exact mobile Task/Run receipts and
Protocol Ready browser dispatch. Physical iPad and Android remain unverified.

The Paper tests preserve both the original receipt and the restart recovery
record under an injected terminal-write failure. A Chromium fixture exercising
the actual download controls observed interruption and one start per explicit
retry. The Paper backend suite passed with 18 skips.

CI full also failed at the standalone Computer Use `--locked` build. Clean
`11976ca60` reproduces the resolver error because its standalone lockfile
lacks the SHA-256 dependency already declared by `pero-contracts`. Regenerating
that lockfile adds the missing packages while retaining the existing versions.
