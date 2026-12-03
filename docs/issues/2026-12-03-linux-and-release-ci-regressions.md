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
