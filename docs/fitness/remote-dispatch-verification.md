# Remote dispatch verification

Date: 2026-10-28. Design: [ADR 0002](../adr/0002-remote-task-dispatch.md)
and [ADR 0003](../adr/0003-github-issues-and-client-claims.md).

## Implemented and exercised

The control plane is Go with real PostgreSQL. An independent Rust Worker reuses
the existing ACP runtime; neither task scheduling nor future Kubernetes provider
ownership moves into Rust. The original baseline starts with manual Tasks and
operator credentials. The current extension adds read-only GitHub intake and
project-scoped client claims; its checks are listed separately below.

The following baseline results were recorded before the shared-client extension.
They do not stand in for its final combined checks.

| Check | Result |
| --- | --- |
| Go `go test -race ./...` with an isolated PostgreSQL database | Passed |
| Go `go vet ./...` | Passed |
| Worker unit and HTTP/ACP subprocess tests | 12 passed |
| `npm run check` | Passed: TypeScript, themes, 219 bilingual keys, generated contracts |
| `npm test` | Passed before the final Worker size-bound additions; the updated Worker suite then passed separately |
| `npm run test:contracts` | Passed; every observed Host line conforms |
| `npm run test:remote` with real Electron, Go, PostgreSQL and independent Worker | Passed |
| Existing `npm run test:e2e` conversation suite | Failed at the existing single-wheel scroll assertion; see incident below |

The database cases exercise concurrent claims, durable restart, frozen input,
operator/Worker/project/instance scope separation, expiry during a row-lock wait,
duplicate claims/events/results, cancellation races, Worker quarantine, Unicode
limits and response byte bounds. They use isolated schemas and remove them.

The actual Desktop flow creates two drafts through the GPUI form, explicitly
dispatches them, observes persisted ACP output, cancels a silent execution after
confirmation, restarts the Go service, recovers the same Tasks, checks connection
errors and loads 51 Tasks across pages. English, dark and 1000px-wide views and
the unconfigured state were captured. A native Workbench menu/shortcut opens
remote tasks. Cloud credentials are absent from renderer state and local Agent
environment. Test configuration and artifacts stay outside user repositories.

Worker fault injection also exercised supervisor SIGKILL and restart: descendant
processes stopped, the original Run entered `reconcile`, and its prompt ran once.
The ACP SDK's separate process group required explicit descendant-group cleanup.
See [cleanup incident](../issues/2026-10-28-remote-worker-descendant-cleanup.md).

## GitHub intake and shared clients

The extension imports stable GitHub Issue identities, preserves frozen goals and
source revisions, and separates latest provider metadata from the goal accepted
for execution. Closed or stale sources block new execution. Operator-provisioned
clients can claim, release and execute project-scoped Tasks; these claims do not
write GitHub assignees. Label-gated automatic dispatch is opt-in and cannot take
an existing human claim or silently rerun previously dispatched work.

| Current extension check | Result |
| --- | --- |
| Go `go test -race ./...` with isolated PostgreSQL | Passed, including source/client ownership and provenance cases |
| Go `go vet ./...` | Passed |
| `npm run check` | Passed: TypeScript, themes, 239 bilingual messages and generated contracts |
| `npm run build` | Passed: generated fonts, Host, GPUI WASM, Web and Desktop |
| Local complete-font reuse without Python/downloads; cached-font build with network disabled | Passed; generated binaries/stamp ignored by Git |
| Public GitHub read against `api.github.com` | Passed; details below |
| `npm run test:github`: actual Electron clients + Go/PostgreSQL + independent ACP Worker + fixture GitHub | Passed, including changed/closed sources, dark and 1000px-wide client views |
| `npm run test:remote` against the combined implementation | Passed: 51 Tasks, no page errors; create/execute/cancel/reconnect/pagination and English/dark/narrow views |

The public-source check read `phodal/pero` without a provider token. Startup
imported Issue #2 as one draft with automatic dispatch disabled and no Run. A
subsequent manual sync returned HTTP 200 with zero new imports, zero dispatches,
`partial:false` and no errors. An overlapping manual request during startup
returned the expected 409 while the single sync owner was running. This was
read-only provider access; no GitHub label, assignment or Issue-state write was
performed. Evidence: `test-results/github/live-source.json`.

The Desktop/GitHub harness uses deterministic provider and ACP fixtures with real
Electron windows, the actual Go API, PostgreSQL transactions and an independent
Rust Worker. The completed flow passed Desktop source sync, automatic dispatch
once, project scope, claim conflict, release/claim handoff, Worker execution, both
clients observing the same Run, and credential exclusion. After an upstream edit
and closure, frozen goal/source and the entire Run remained unchanged. Clicking
the disabled Execute button added zero dispatch requests in either state; visible
warnings explained recovery. Dark and 1000px-wide client layouts also passed,
with no page errors. Evidence is
`test-results/github/result.json` and the `operator-before-sync`,
`automatic-policy`, `available`, `alice-claimed`, `bob-executed`, `source-changed`,
`source-closed`, `client-dark` and `client-narrow` screenshots in that directory. This workflow is
protocol/interaction evidence, not a real-model or production acceptance claim.

## Reproduce

Build with `npm run build` and `npm run build:worker`. Set
`PERO_TEST_DATABASE_URL` to a disposable PostgreSQL database, then run
`npm run test:remote`. For the shared source/client flow, use the same disposable
URL with `npm run test:github`. Run Electron suites sequentially. Database credentials are
configuration; no production database or remote deployment was touched.

Generated evidence: `test-results/remote/result.json`,
`test-results/remote/worker-faults.json`, and the `empty`, `create-form`, `draft`,
`completed`, `running`, `cancel-confirmation`, `cancelled`, `connection-error`,
`english`, `dark`, `narrow`, `unconfigured` PNGs in the same directory.

## Limits and remaining work

This is macOS local multi-process protocol acceptance with an ACP fixture, not
real-model, deployed Linux, Kubernetes, packaged Desktop or production acceptance.
The Worker uses approved trusted checkouts and Unix process supervision; it is
not an adversarial sandbox. Remote unattended permission requests are denied.
Task execution success does not establish candidate verification or acceptance.

ROADMAP ingestion, GitHub OAuth/webhooks/writeback, credential revocation and
explicit reconciliation/source-refresh UI for previously executed goals,
independent verification, PR publication, Kubernetes providers and deployment to
openpero.com remain unimplemented. The Go service has configurable listen,
database and token settings for a future separate deployment.

During the [master worktree integration](worktree-integration.md), the
[conversation scroll follow](../issues/2026-10-28-conversation-scroll-follow.md)
regression was resolved by cancelling stale layout-follow requests after reader
movement. The original single-wheel assertions passed twice, and the full
Desktop tool/conversation and i18n suites passed. The combined remote suite
again passed with 51 Tasks, and the two-client GitHub flow passed with frozen
source/Run evidence and no requests from disabled Execute controls. The earlier
failure table is retained as historical evidence from the original slice.


## 2026-11-13 — Scoped creation and observed machines (#223)

Source: `codex/self-hosted-machines` over `master d41f19b56`; implementation
commits `6c20242c` through `37da6c04`. Acceptance harness and this record were
uncommitted during the run. P0 recovery PR #222 is a separate branch and was
not folded into this slice. No public environment was changed.

| Check | Observed result |
| --- | --- |
| `go -C server test -race ./...` with `PERO_TEST_DATABASE_URL` | Passed against real isolated PostgreSQL schemas, including scoped creation, atomic creator claim, receipt replay, forged input, capabilities, private occupancy and disable |
| `node scripts/cargo.mjs +nightly-2026-10-28 test -p pero-ui --features native --lib` | 79 passed; includes target compatibility and existing Native connection tests |
| `npm run check` | Passed: TypeScript, generated contracts/tokens/icons and 1214 bilingual messages |
| Wasm build + wasm-bindgen + `npm run build:web`; `node scripts/build/desktop.mjs` | Passed; existing dead-code/eval/import.meta warnings remain |
| `node tests/e2e/self-hosted-machines.mjs` with isolated database | Passed: real Electron client credential, Go HTTP, PostgreSQL, independent Rust Worker and deterministic ACP fixture; two tasks, zero page errors |

The loopback proxy forwards creation to the real server, then drops the first
successful response. The UI retains its draft. A second real click sends the
same idempotency key and receives the same task ID; the list contains one task.
A different enrolled machine with the same capability cannot claim the explicitly
targeted queued Run. The selected independent Worker executes ACP and uploads
session events. A second `wait` task reaches running, then the actual Stop and
confirmation controls drive it to cancelled. Presence is checked independently
of occupied Run state. The pure expiry table fixes time explicitly, including
the exact 15-second boundary; no timestamp sleeps or public-network tests.

Inspected local screenshots in
`test-results/self-hosted-machines/desktop/`: `create-form`, `creation-retry`,
`target-detail`, `completed`, `running`, `cancel-confirmation`, `cancelled`,
`workers-idle`, `workers-dark`, `workers-narrow`, `tasks-narrow`. A preceding
probe's `workers-running` shows the real active task alongside unknown and idle
machines. The settings layout retains readable names, status and project scope
in light/dark at 1280px and 1000px window widths. The final task-list capture waits
for observable pixel stability after the settings closing animation. Evidence:
`result.json`. Screenshots remain local at the user's request.

Reproduce after building the Host, Worker, Wasm/Web and Desktop:

```sh
PERO_TEST_DATABASE_URL='<disposable PostgreSQL URL>' node tests/e2e/self-hosted-machines.mjs
```

`PERO_TEST_ELECTRON_EXECUTABLE` optionally selects an existing Electron executable.
The suite creates/drops its own schema and closes its owned processes. The local
PostgreSQL instance uses a private Unix socket; no literal TCP port is bound for
that database. HTTP servers bind ephemeral loopback ports.

Limits: Native adapter source and library behavior compiled/tested, but its new
client creation route and actual Native window have no independent end-to-end
acceptance here. No signed/package installation, real model, scientific verdict
or P1 production rollout is established. The general writable-agent approval and
persistent follow-up work remain separate. New clients accept old observation-free
responses; old clients with closed schemas need updating before the new server
Worker fields are rolled out. Keep API contact observation separate from machine
readiness and execution permission.

## 2026-11-20 — Native scoped task acceptance (#223)

The Native runner reuses the Electron scenario's loopback Go/PostgreSQL
environment, scoped Client, targeted Worker, compatible spare, incompatible
machine and ACP fixture. The HTTP proxy drops the first successful creation
response after PostgreSQL has committed the task. It records each successful
creation's idempotency key and task ID, and the Worker ID requested by the UI
at dispatch. The window operator drives the actual GPUI controls while the
runner checks the resulting API state and Worker exit.

Run from macOS with an isolated `PERO_TEST_DATABASE_URL`, Node, Go and `psql`
available. Build the preview and the distribution with the existing commands,
then run the scenarios serially:

```sh
npm run build:macos-native
node tests/e2e/native-self-hosted-machines.mjs --preview 'target/native/Pero.app'
npm run package:macos-native
node tests/e2e/native-self-hosted-machines.mjs --dmg /absolute/path/to/Pero-macos-arm64.dmg
```

In the window, open **Settings → All settings… → GitHub Connector**, then
connect as **Project client** with the loopback URL and disposable token
printed by the runner. Press Escape, then open **Projects → All project tasks
→ New task**. Follow the runner's task titles and instructions.

- After the first error, inspect the retained title, instructions, completion
  criteria and machine before retrying `Create draft`. The runner checks that
  both requests used the same key and returned the same single, creator-claimed
  task. The detail should open with the selected machine retained.
- Delegate each task explicitly to `Research machine`. The runner checks the
  dispatch request and rejects a claim by the compatible spare before starting
  the selected Worker. Observe `Agent finished` and the execution log for the
  first task. The runner checks for a saved ACP session event.
- Wait for the runner to confirm the ACP turn has started and for `Running on
  Research machine` in the second task. Use `Stop` and `Stop execution`.
  Inspect the confirmation and observe `Stopped` after the Worker confirms
  cleanup. The runner checks the same Run records `cancelled` and the Worker
  exits zero. Press Enter only after checking the window states.

The DMG mode mounts the image read-only, copies the App out, detaches the
image, verifies the copy with `codesign --verify --deep --strict`, then runs
it from a temporary home outside the checkout. Its Worker comes from the
installed bundle. Both modes use an ephemeral Native credential store and
remove their application home, database schema and owned processes on exit.
The runner also cleans up when interrupted or when the Native window closes
before acceptance completes.
Successful receipts and Native logs are written under
`test-results/self-hosted-machines/{native-preview,native-installed}/`.

Observed on macOS 27.2.1 arm64, with runtime source `eedf6162a` and the
acceptance-script changes in the working tree:

| Surface | Observed result |
| --- | --- |
| Actual Native preview window | The connection error was visible with all inputs and the machine selection retained. Retry reached the claimed task. Progress and the execution log showed the first Run complete, then the second Run showed `Running on Research machine`, the explicit confirmation, `Stopping` and `Stopped`. |
| Installed Native from local DMG | The failed submission retained the draft and machine, and retry recovered the same receipt. The copied App showed the completed log, running machine, stop confirmation and `Stopped`. The Worker came from the image, and the App resolved its bundled runtime from outside the checkout. |
| Go/PostgreSQL and independent Worker | Each run created two tasks in total. The successful task retained 15 events. Both dispatches identified the selected Worker and excluded the compatible spare. The cancellation Run reached `cancelled` and its Worker exited zero. The temporary schemas were removed. |

`npm run check`, `go -C server test -race ./...` against the isolated
PostgreSQL instance, and the existing `node scripts/release/native-smoke.mjs`
also passed. The local DMG is 81,646,896 bytes with SHA-256
`12be4d4dcee19c8592643e647ab071522a07b5e45c8350c27c05007748c2cd86`.
Image verification and the copied App's strict ad-hoc signature check passed.
The temporary install location produced a macOS URL-handler registration
warning. This run used the scoped token form and ephemeral credentials.
It did not exercise GitHub OAuth callbacks, Keychain persistence, Gatekeeper
or notarization, public release distribution, or production deployment.

## Go harness with Codex exec-server, 2026-11-21

A macOS 27.2.1 arm64 development Electron client dispatched a Run to the
independent Rust Worker. The Worker launched the SHA256-pinned Go ACP harness
in its native shell approval configuration. A loopback model selected two real
Shell calls. The harness started codex-cli 0.154.0 over private stdio for each.

- The first Shell read a random marker from the workspace. The sandbox denied
  reading a sibling file. The model-side tool receipt and persisted Run event
  agreed on exit code 0, stdout and stderr, including newlines.
- The second Shell printed a different marker and started a 120-second sleep.
  OS process inspection confirmed the live exec-server → Bash → sleep chain.
  Clicking Stop and confirming in Electron produced a persisted `cancelled`
  Run with summary `Cancellation requested by Cloud`. All three PIDs disappeared.
- The second call's partial stdout did not reach the persisted Run events.
  The native foreground tool emits its ACP tool result at completion, and the
  Worker leaves its event-consumption loop when a renewal reports cancellation.
  The direct Go transport test independently observed partial stdout and confirmed
  shell and child exit after cancelling the Go context without the Worker.

Run `node tests/e2e/exec-server-shell.mjs` with a built development Desktop,
`PERO_TEST_DATABASE_URL` for loopback PostgreSQL and
`PERO_TEST_CODEX_EXECUTABLE` set to the installed Codex binary. By default the
fixture uses the development Host and Worker under `target/debug`;
`PERO_HOST_EXECUTABLE` and `PERO_WORKER_BIN` can select built binaries.
This run used Host and Worker binaries from the local #223 package acceptance.
Screenshots and the machine-readable receipt are in `test-results/exec-server-shell/`.
The direct check runs with the same Codex variable and
`go -C agent/harness/go test -race ./shell -run TestExecServerForegroundCancellation`.

### Cancellation retains Shell output, 2026-11-22

The Worker now forwards cancellation to ACP, collects its final events for a
bounded grace period, and flushes its journal before completing the Run. The
existing Run event text displays stdout and stderr from the cancelled Shell.
The full bounded Shell result remains in the ACP event data, including its
abort status and stream truncation flags.

Repeated the fixture on macOS arm64 with a freshly built Worker and Go ACP
harness, the existing development Electron and Host, and real Codex 0.154.0.
After clicking Stop and confirming, the saved Run and Desktop showed
`cancelled`. Refreshing Desktop reloaded the exact two output markers from
PostgreSQL. The execution log showed stdout and stderr separately. OS process
checks found that the Worker executor, Go Agent, exec-server, Bash and sleep
had all exited. The model tool choices were supplied by the loopback fixture.

### SIGTERM before forced cleanup, 2026-11-22

The macOS Desktop fixture now waits until the Shell has installed its SIGTERM
trap and its child has set SIGTERM to ignore. After the Desktop stop
confirmation, the trap writes both output streams, records the still-running
child, and exits with status 23. The Go harness continues collecting output
through its 200 ms native Shell grace and escalates to SIGKILL.

The Run detail returned both pre-cancel and cleanup output from PostgreSQL
after refresh, along with exit code 23 and an aborted Shell receipt. The Run
itself settled as `cancelled`. OS checks confirmed that the Worker executor,
Go Agent, Codex 0.154.0 exec-server, Bash, and the SIGTERM-ignoring child had
exited. The direct real-Codex Go test also checks that cancellation waits for
the configured grace and captures both streams without Worker supervision.

### Worker restart before event upload, 2026-11-22

Run the same fixture with `node tests/e2e/exec-server-shell.mjs --restart`.
The loopback proxy rejects the first batch containing the SIGTERM cleanup
receipt before forwarding it to the real control plane. The first Worker
exits with a saved `cancelled` outcome and unacknowledged events. The Run is
still `cancel_requested` in PostgreSQL. The fixture restarts the Worker with
the same journal and checks its persisted acknowledgement at the completion
request boundary.

The previous Worker submitted completion while events 10–13 were still
unacknowledged. The fixed Worker acknowledged event 13 before submitting
`cancelled`, reused the original Run instance and generation, and made no
additional model calls. Refreshing Desktop showed the recovered stdout and
stderr, including both SIGTERM cleanup markers. The restarted Worker exited
successfully and all five execution PIDs were gone. Evidence is under
`test-results/exec-server-shell-restart/`.

## Multi-Agent Worker enrollment and placement, 2026-11-29

The macOS Native development window used a disposable profile, a loopback Go
control plane and local PostgreSQL, based on `c7e906c41` with the implementation
changes. In Settings → Workers, the shared checkbox replaces the single-select
menu. Two fixture Agents could be selected at once. After enabling the device,
the Worker became idle and the service returned both authorized tuples and both
observed capabilities. The existing project and folder selection, explicit
enablement and Worker process controls remained part of the flow.

A separate loopback run used the actual Rust Worker and an ACP subprocess
fixture. The Worker enrolled with two authorized Agents and initially reported
one installed Agent. Explicit placement for the missing Agent returned 409.
Making that Agent available refreshed the listing without restarting the Worker.
The original task then completed through that Agent. Removing both produced
an empty availability report. The Server regression also checks that reports
cannot grant an Agent and that the default listing retains its existing schema.

The Native selector now filters machines after the task Agent is selected.
Its compatibility cases are covered by the Native library suite. The Native
window was inspected for registration. The task picker was exercised by library
and placement tests. Electron window, signed packages, real model login and
hosted deployment are outside this verification.

### Real Codex ACP placement, 2026-11-29

A macOS arm64 loopback Go control plane and isolated PostgreSQL database saw
three online Worker processes. One had Codex installed and authorized. A
second was authorized but its local catalogue did not contain Codex. A third
had Codex installed but was authorized only for the comparator Agent.
`GET /api/client/v1/workers?view=observed` exposed exactly one Codex candidate.
Explicit dispatch to either other Worker returned HTTP 409 for the same task.

The compatible Worker launched Codex ACP 2.3.0 and its bundled Codex CLI
0.164.0, using the advertised `gpt-6.1-sol` model. Run
`run_675a99f49ce4d70a4127c3f157b26e1d` retained the selected Worker and
`spec.agent_id=codex`. Its 48 persisted events included the actual adapter
identity, session readiness, and `end_turn`. The final response exactly matched
a random value stored only in a read-only probe in the selected workspace.
The test checked the reply independently of the Run status.

An earlier attempt using the account's configured default model was rejected by
the provider. The older adapter returned that error as message text and still
sent `end_turn`; a succeeded Run therefore did not satisfy the probe check.
The passing run selected a supported model from the adapter's advertised
catalogue. This used a real model and a local control plane on one host.

### Review follow-up for PR #284

- Replayed listing and enrollment with the published macOS arm64 Electron
  `v0.1.0-dev.20261112` package. The package checksum and the copied App signature
  verified. The legacy client rejected a deliberately injected rich response,
  recovered the same committed enrollment receipt with the identity response,
  and started its bundled Worker. The development client received the observed
  capability from the same Go server.
- PostgreSQL regression tests reject placement and claim with a fresh empty
  report. After aging the report past its window, the original compatible Run
  is claimable by a Worker that sends no Agent reports. An authenticated report
  with more than 256 local pairs keeps only the device's enrolled pairs.
- Worker subprocess tests check that a missing or unreadable Agent catalogue
  never consumes a new Run, including when an older Server has no report route.
- Mixed Worker fleets retain the local Agent choices needed for operator-provisioned
  Workers. A saved Agent that disappears from the catalogue remains removable.

## Worker MCP inventory, 2026-11-29

A macOS arm64 Native development build from `4254b0830` with the inventory
changes connected to a loopback Go control plane and isolated PostgreSQL.
An independent Rust Worker initialized an authenticated Streamable HTTP MCP
fixture, read two pages, and reported `get_document` and `search_documents`.
The report exposed server and tool names. It omitted the HTTP credential and
tool descriptions. A second server on the same Worker could not start.
The Native Settings → Workers window showed both tool names and the failed
server under Research machine. Two other enrolled machines displayed their
registered Agents with no discovery report. The dark-theme settings window
was reviewed at 760 × 673 logical pixels.

The Worker subprocess regression covered stdio pagination, configured tool
policy, unavailable servers and continued claim polling. The Go race suite
with PostgreSQL covered project scope, unenrolled bindings, distinct empty and
failed discovery states, and the legacy observed response. Electron runtime,
signed packages, and hosted deployment were outside this verification.

The follow-up Native layout review used the same loopback fixture and window
size. Workers opened directly on the compact machine list. Set up this device
opened a dedicated configuration view with the project, local folder and
Agent choices first. Selecting the granted project preserved the selected
value and kept submission disabled while the other required fields were
empty. Cancel returned to the list with the observed tools still visible.
No device was enrolled during this layout check.

The Workers directory redesign was checked in the macOS Native preview,
with the same Go/PostgreSQL fixture and actual Worker inventory. The directory
showed compact rows and distinguished observed Agents from registered Agents.
From Research machine, the MCP group expanded to show both names while the
unavailable server kept its discovery state visible. Returning restored the
directory. The setup form showed the selected project, folder, workspace and
Agent next to Enable this device. Cancel returned without enrolling.
Dark mode was checked across list, details and setup, and light mode was
checked on the directory at 760 × 673 logical pixels.

## 2026-12-02 — Public v0.1.0 task acceptance (#223)

The published macOS arm64 Electron and Native DMGs and standalone Linux x64
Worker archive matched the [v0.1.0 release checksums][pero-v010]. Both Apps
were copied from read-only mounts on Phodal-Studio (macOS 27.2.1 arm64) and
passed strict signature verification. The repository installer installed the
published Worker in an isolated Ubuntu 24.04.4 x86_64 VM. Its executable hash
matched the executable streamed from the archive.

The Go control plane was built from the same release tag, `fe5d08c82`, and used
isolated PostgreSQL. The installed Worker connected through an SSH reverse
forward on guest loopback and ran the ACP fixture. Each Desktop client used a
disposable Project client, one targeted Worker and a compatible spare.

- Electron and Native retained the draft after the first committed creation
  response was dropped. Retry recovered the same creator-claimed task. The
  explicitly selected Worker ran it and the compatible spare could not claim
  it. Both clients showed execution progress and confirmed cancellation of a
  second task. The Linux Worker exited zero on all four attempts.
- Electron reported zero page errors. The light, dark and 1000 px narrow
  captures showed the machine names and status. Native showed
  `Running on Research machine`, `Stopping` and `Stopped`. Its successful and
  cancelled Runs retained 15 and 5 events respectively.
- With the same installed clients against `master` at `c6245536a`, selecting the
  enrolled Worker left the Workspace at `default` and failed to populate its
  Agent. Electron's assertion expected `repo` and failed before draft
  submission. Native showed `Not observed` instead of the machine's presence.
  Both installed clients request `GET /api/client/v1/workers` without a view.
  On the release tag this returned registered capabilities and observation.
  The current server returns only identity on that request for the older
  closed-schema client, as verified by [PR #284][worker-284].

Run either suite with `PERO_TEST_DATABASE_URL` and
`PERO_TEST_SERVER_BINARY` set to the isolated database and the selected server
build. Set `PERO_WORKER_BIN` to a launcher for the installed Worker. It receives
`--once`, the fixture URL and the scoped Worker token. Set up the Agent fixture,
workspace and journal on the execution machine. For Native, pass
`--dmg /path/to/Pero-Native-macos-arm64.dmg` to
`tests/e2e/native-self-hosted-machines.mjs`. For Electron, set
`PERO_TEST_INSTALLED_ELECTRON_EXECUTABLE` to the executable in the copied App
and run `tests/e2e/self-hosted-machines.mjs`. Receipts and screenshots remain
local. The runs used loopback services, scoped tokens and deterministic ACP
responses.

The published set passed with its matching control plane. Its upgrade
compatibility is recorded in the v0.1.3 verification below.

## 2026-12-04 — Desktop-first Worker compatibility (#223)

[Pero v0.1.3][pero-v013] published from tag commit
`396d769bb6113d66677cd562552e3af3534f9ceb` in [release run 47302923485][release-47302923485].
The workflow validated all five archive manifests, verified the aggregate
SHA256SUMS and smoke-tested the Desktop packages on their native runners.
The two downloaded macOS DMGs and the standalone Linux Worker matched the
public checksum list. Both Apps were copied from read-only mounts and passed
strict signature verification. The repository installer installed the Worker
on Ubuntu 24.04 x86_64, and its executable hash matched the archived binary.

Both installed v0.1.3 macOS clients passed the same creation, lost-response
retry, specific Worker, execution progress and cancellation checks against each
of these isolated deployments:

| Control plane | Standalone Worker | Electron | Native |
| --- | --- | --- | --- |
| v0.1.0 (`fe5d08c82`) | Published v0.1.0 Linux x64 | Passed | Passed |
| Master (`08ca78d83`) | Published v0.1.3 Linux x64 | Passed | Passed |

The scenarios selected the registered `repo` workspace and `fixture` Agent
before choosing a compatible machine. In each deployment the clients displayed
Worker observation, excluded the incompatible Worker from selection and
retained the explicit target through dispatch. The compatible spare could not claim the Run.
Both Electron runs reported zero page errors. Native reached Agent done and
Stopped, with 15 success events and 5 or 8 cancellation events. The full Go race
suite passed with PostgreSQL. It covers the original closed-schema identity
response and the explicit observed response used by v0.1.3.

For this control-plane upgrade, install Desktop **v0.1.3 or later first**.
The explicit `view=observed` request works against both tested control planes;
the v0.1.0 Desktop uses the identity-only request on the newer one. This is
standalone release acceptance with scoped local clients and deterministic ACP
responses. Hosted deployment remains separate.

[pero-v013]: https://github.com/phodal/pero/releases/tag/v0.1.3
[release-47302923485]: https://github.com/phodal/pero/actions/runs/47302923485
[pero-v010]: https://github.com/phodal/pero/releases/tag/v0.1.0
[worker-284]: https://github.com/phodal/pero/pull/284
