---
kind: feature
status: resolved
date: 2026-11-13
github_issue: 223
github_state: closed
github_url: https://github.com/phodal/pero/issues/223
related: https://github.com/phodal/pero/issues/219
pull_request: https://github.com/phodal/pero/pull/224
---

# Self-hosted machines: scoped task creation and observed execution targets

P1 reuses existing device enrollment, Task/Run, claim/dispatch/cancel and local approvals. Users need to create a task within their project grants, choose a compatible execution machine, and distinguish unknown/offline/online observations from busy or unresolved execution. Existing UI creation is operator-only; Worker rows currently infer idleness from incomplete loaded task pages.

The control plane remains the execution authority. Presence records authenticated contact, never grants permission. Capabilities come from enrollment, not heartbeat assertions. Busy/reconcile references come from existing Runs. A client-created task is atomically claimed by its creator; retries are scoped to that client. No alternate task queue, Agent loop or blanket tool approval is introduced.

Reuse the existing GPUI task form/detail and Worker page plus Electron/Native adapters. Preserve draft input after failures, operator workflows, shared task claims, legacy workers and old-server unknown-state presentation. Add target selection in execution detail; draft creation itself does not execute. Current native sandbox-required approval remains explicit and unchanged; general writable-agent approval and persistent follow-up remain separate slices.

## Acceptance

- [x] Scoped creation, receipt replay and forged-source rejection over real PostgreSQL.
- [x] Idle and active Worker contacts update presence; expiration is evaluated by a pure domain rule.
- [x] Project-scoped capability/status listings and existing execution controls remain correct.
- [x] Electron client creation and Native adapter implementation/build.
- [x] Actual Native-window client creation and execution acceptance.
- [x] Locally built macOS arm64 Native DMG, installed copy and bundled Worker.
- [x] Public v0.1.0 Electron and Native installation acceptance with the standalone Linux Worker and matching control plane.
- [x] Closed-schema Electron `v0.1.0-dev.20261112` listing and enrollment contract on the current control plane ([#284](https://github.com/phodal/pero/pull/284)).
- [x] Verify the Desktop-first upgrade path with public v0.1.3 clients against both the v0.1.0 and newer control planes.
- [x] Real Desktop creation, target selection, progress and cancellation; inspect light/dark/narrow states.

## Implementation and verification

Implementation is isolated on `codex/self-hosted-machines`, based on `master`
`d41f19b56`, with five focused implementation commits ending at `37da6c04`.
It reuses the Task/Run receipt transaction and Worker authentication contact;
there is no new heartbeat endpoint or scheduler. Scoped creation rejects forged
source/parent identity. A selected incompatible/removed machine blocks dispatch
until the user chooses again; it never silently becomes an unrestricted target.

UI migration: the existing operator-only task form now admits scoped clients;
creation is still a draft and dispatch remains a separate explicit action.
The Worker settings page changes from fixed four-column rows to name/status plus
project/current-task lines, so the actual settings panel fits. It uses public
Kit buttons, existing typography and palette roles; no token or generated asset
was manually edited. Status previously inferred from loaded task pages now uses
server observation, retaining unknown state for older servers and preserving
private Run identifier filtering.

Real loopback Go/PostgreSQL HTTP acceptance and full server race tests passed.
The real Electron/Go/PostgreSQL/independent Worker suite passed with two tasks,
zero page errors, a lost creation-response replay, exclusion of a compatible
spare machine, ACP execution events and confirmed cancellation. Chinese/light,
English/dark and 1000px window screenshots were inspected. The busy Worker page
was inspected in a separate probe. See the dated section of
[remote dispatch verification](../fitness/remote-dispatch-verification.md).

At #224 merge, Native library tests passed (79), and the Native HTTP creation
flow still needed a real-window run. This was deterministic ACP fixture
execution. Public release and deployment are separate from merge. General
writable-agent approvals and persistent follow-up remain outside this slice.
Release updated Desktop clients before enabling the new Worker response fields,
since older clients have a closed response schema.

The user requested that screenshots remain local; no PNGs are committed or
uploaded. Keep #223 open for integration/release acceptance; #219 remains the
architecture/reference issue and #222 remains the independent P0 recovery fix.

Implementation PR: [#224](https://github.com/phodal/pero/pull/224), merged as `60c800888`. GitHub #223 was rechecked on 2026-11-15 and remains open for Native/release acceptance; merged implementation alone does not complete those gates.


### CI baseline comparison before merge

PR CI job `131798570034` reports ten failures: one stale Desktop CI matrix
assertion and nine Paper source-navigation fixture failures (`undefined.props`).
Running those same two test files on PR head and clean `master d41f19b56`
reproduces the identical ten named failures (13 pass, one platform skip on macOS).
The workflow/test/Paper sources are unchanged by this PR. Server Bazel and Go
jobs pass. This records a baseline CI failure, not an all-green CI claim.
Evidence is retained at `test-results/self-hosted-machines/ci/` in the main
workspace. The temporary baseline worktree was removed after comparison.

### Native and local installation acceptance — 2026-11-20

The visible Native preview and the App copied from the locally built macOS
arm64 DMG passed the same scoped task scenario against real Go/PostgreSQL.
Both kept the draft after the first successful response was dropped, retried
with the same task identity, excluded a compatible spare, showed the chosen
machine running and displayed `Stopped` after cancellation. The installed
scenario ran the Worker bundled in the DMG. See the
[observations, commands and receipts](../fitness/remote-dispatch-verification.md#2026-11-20--native-scoped-task-acceptance-223).

### Public v0.1.0 installation acceptance — 2026-12-02

Both public macOS clients completed the scoped creation, retry, targeted
execution and cancellation scenario with the public standalone Linux Worker
and Go/PostgreSQL at the release tag. The Electron check also covered dark and
narrow windows. On `master` at `c6245536a`, both apps could list and select
machines by name, but selection no longer supplied the registered workspace
and Agent. The identity-only default that preserves the older preview client
omits those fields and presence. Keep this issue open for the version transition
and see the [release verification record](../fitness/remote-dispatch-verification.md#2026-12-02--public-v010-task-acceptance-223).

## Public v0.1.3 upgrade acceptance — 2026-12-04

The [v0.1.3 release](https://github.com/phodal/pero/releases/tag/v0.1.3)
restores Worker observation through the explicit observed view. The published
Electron and Native macOS clients passed creation, retry, target selection,
progress and cancellation against both the v0.1.0 and newer control planes
using the respective public Linux Workers. Upgrade Desktop to v0.1.3 first.
The v0.1.0 Desktop retains the identity-only response on the newer server to
preserve the closed-schema contract shared by the older preview. See the
[upgrade acceptance](../fitness/remote-dispatch-verification.md#2026-12-04--desktop-first-worker-compatibility-223).
