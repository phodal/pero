---
kind: issue
status: open
date: 2026-12-03
---

# Linux CI and release-notes regressions

On `master@ad54bb17`, [Linux CI](https://github.com/phodal/pero/actions/runs/47052426008)
failed on four concrete checks. Bazel's repository-action cache was stale for
the current dependency inputs. The Paper availability fixture aliased the
SDK package root and inadvertently rewrote its `/pages` export. The App
Agent fixture still referenced the pre-move Electron source directory. A
Notebook editor fixture destroyed its editor before React unmounted it.
Scientific Viewer was canceled in this run; the cancellation is not a test
failure or a pass.

Separately, the [v0.1.3 publish job](https://github.com/phodal/pero/actions/runs/46853198210/job/143408152416)
built and verified its release packages but aborted before upload. Node's
synchronous descriptor read could fail with `EAGAIN` while waiting for the Git
log pipe. The changelog CLI now consumes the UTF-8 stream through EOF. Tag,
trusted CI, artifact validation and publication rules are unchanged.

Local checks: Bazel frozen-lock checks and protocol target; Paper availability;
the built Rust Host and actual Electron adapter in the App Agent contract;
Notebook interchange on Node 22 and Python 3.12; a delayed, split UTF-8 Git-log
fixture that fails on the old CLI and passes after the fix. The hosted CI must
be verified separately. This change does not publish a release or retry the
failed release job.

On the first run after syncing with the ontology merge, the Electron Team
board check saw a board update from B and sent a prompt on A before B's turn
released the shared workspace. Host correctly rejected the overlap. The
fixture still reads B's board while A is selected but now waits for B's
`turn_finished` receipt before prompting A. No runtime lease rule changed.

## Hosted status on 2026-12-04

The [post-merge push CI run](https://github.com/phodal/pero/actions/runs/47083827161)
passed on `577bc11bc`, including the frozen Bazel checks and Linux core checks.
The Bazel failure belongs to the existing
[lockfile tracker](2026-10-29-master-build-lockfiles.md).
The [scheduled Linux run](https://github.com/phodal/pero/actions/runs/47195573313)
passed the executed App checks. Its Native Shell job was canceled and the gate
failed. [Scheduled full CI](https://github.com/phodal/pero/actions/runs/47195220362)
also failed. The release changelog fix is on master in `4b97864d2`. The original
[tagged publish](https://github.com/phodal/pero/actions/runs/46853198210)
retains its failed attempt. [Release run 47302923485](https://github.com/phodal/pero/actions/runs/47302923485)
used the same tag commit and the fixed release workflow on master. All five
packages, combined checksums and notes passed. [v0.1.3](https://github.com/phodal/pero/releases/tag/v0.1.3)
published successfully. This tracker remains open for the scheduled CI failures
recorded above.

## Full-platform and packaging rerun on 2026-12-14

[Full CI on 8af4e39c](https://github.com/phodal/pero/actions/runs/49086319558)
and the [scheduled package canary](https://github.com/phodal/pero/actions/runs/49086587156)
failed on the Paper App Write fixture: the required description was missing.
The common CI typecheck had not included the fixture because its Desktop and
Web include globs still pointed to their old directories. Restore the client
globs and satisfy the actual route contract rather than weakening it. The
Native Objective-C origin-probe compilation failure is already fixed in
[#342](https://github.com/phodal/pero/pull/342).

On the same CI run the [macOS Harness job](https://github.com/phodal/pero/actions/runs/49086319558/job/150992467512)
also failed three worktree assertions. A Mac Studio reproduced the failure:
the background commands completed in their original directories, but
`pwd -P` reported `/private/var` while Go used the `/var` spelling. Compare
against the exact physical fixture paths; the background command and next
Bash command still independently assert their expected workspace.

Branch maintainers can dispatch both full CI and the untagged Virtual Cell
package canary without waiting for the schedule. The canary records the
workflow commit, runs the same archive checks and packaged smoke as the
daily job, and uploads Actions artifacts only. Tagged publication still
requires the existing exact-tag and trusted-CI checks.

The first dispatch confirmed the ordinary core TypeScript check and the
macOS Harness worktree fix. It reached deeper [Windows Rust](https://github.com/phodal/pero/actions/runs/49189073499/job/151319688512)
and [Linux Desktop acceptance](https://github.com/phodal/pero/actions/runs/49189073499)
paths formerly hidden by the first failures. Windows App preparation now
looks up the standard `python.exe` and still rejects anything outside the
required 3.12 minor; the CI-only executable copy is removed. Installations
with several Python versions must put 3.12 first on PATH for creating a
default App environment, or bind an existing compatible environment
through the App's `app_python.apps` setting.

Real Desktop receipts also showed Virtual Cell refusing an unprepared
profile, outdated Chat button coordinates, and moved Data and Control Lab
controls. The test profiles now bind a disposable Virtual Cell venv, click
rendered Chat controls, and check the visible current evidence UI. They
still exercise the real App/Host, saved evidence, negative paths and
cleanup. The separate DeepSeek-style loopback timeout test now isolates a
stalled stream from deliberately delayed uploads; the success and caller
deadline cases retain both delays. These repairs require a new exact-head
full CI and package canary before release readiness can be reported.

A follow-up source-built Mac Studio run using native graphics passed the
full Data, Virtual Cell comparison and Virtual Cell download Desktop
journeys. The fixture Python launcher is resolved before building the
isolated venv because a versioned shim otherwise records the wrong
`pyvenv.cfg` home on this Mac. Control Lab reached all four real solver,
report, export and recovery paths. Its final missing-ngspice check still
needs Linux evidence: on this Mac the Desktop deliberately adds Homebrew's
bin directory to the Host PATH, so an inherited empty PATH cannot hide
the installed ngspice. The test and system installation remain intact.
The Lab suite requires a headed desktop and was not substituted with a
background run.

The next Linux Desktop run reached the original Ask, selection zoom and clone
permission checkpoints. Its two Paper suites then stopped on stale selectors:
the PDF actions menu is portalled outside the reader region, and Research
record now opens a versioned row and detail panel rather than a disclosure.
The new checks still use the real keyboard/menu, select the exact saved
record, reveal its citation, and reopen it after restart.

A separate core contract observed a truncated `session_closed` JSONL record
during normal Host exit. The session journal now serializes a complete
newline-delimited record before appending, rather than writing individual JSON
tokens while the process may be exiting. Existing partial-tail recovery and
the strict restart/read-back test remain in place.

## Hosted status on 2027-01-01

Scheduled [CI full](https://github.com/phodal/pero/actions/runs/53066154802)
failed on `a7705a4` only in Desktop acceptance (`mcp-lifecycle`). The
[MCP lifecycle layout incident](2027-01-01-mcp-lifecycle-layout-race.md)
records that failure and the local wait fix. [PR #383](https://github.com/phodal/pero/pull/383)
merged that wait. Push [CI](https://github.com/phodal/pero/actions/runs/53078997755)
passed on current master `079bb68e0`. CI full has not rerun since that merge,
so this tracker stays open.
