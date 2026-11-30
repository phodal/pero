# Protocol Ready harness

Scope: P0.7 of #256. Leave issue 256 open; reference it only with Refs. Window runs (Electron workbench, GPUI `pero-native`), the node and cargo protocol-ready tests, and the Go protocol-ready tests against a disposable Postgres were run from `121e5bf5d` on `cursor/protocol-ready-windows-256`, rebased on origin/master `0670ae5aeab98c866bfffd8476e601b5cd515840`. The production-binary browser pass (Paper, PDF, research Run, disconnect, cancel/replay) is the earlier record from `a48f2ef3fa7f4f5b9701e025fe1c1baf8c3f5b92` and was not repeated on this base. Dispatch uses the existing control-plane receipts. Browser pairing of a Worker is out of this record.

The corpus is `protocol/fixtures/protocol-ready/corpus.json`. Contract checks, loopback execution, and a physical device are separate columns. Emulation is not a device result.

## Matrix

| Operation | Carrier | Platform | Contract | Actual execution | Real device |
| --- | --- | --- | --- | --- | --- |
| version negotiation | SDK snapshot | browser, Electron, Native | corpus `version` | `scripts/ci/protocol-ready.test.mjs` calls `capabilityOutcome` and does not open a transport | NOT_VERIFIED |
| agent status dispatch | local `/host` envelope | Electron | corpus `dispatch` `agent-status` | Pero workbench window: `scripts/ci/protocol-ready-electron-product.mjs` (opt-in) launches `desktop/src/main/index.ts`, clicks the real `paper-agent` sidebar shortcut, and when Host gates open on locked Python deps clicks the workbench **Prepare environment** control (`apps_prepare`); the workbench then issues `apps_open` and creates the `pero-app://paper-agent` iframe. `fetch('/host/capability')` runs inside that frame through `protocol.handle('pero-app')` → `DesktopApps.serve`. Requires generated `apps/paper-agent/backend/pero_source_tools.py` (`node scripts/build/source-parsers.mjs`). Real `pero-host` behind a recording shim that answers only `agentrun` locally. CI still has `protocol-ready-shell.test.mjs` (adapter only) and opt-in bare `protocol-ready-electron-shell.mjs` (not Pero.app) | NOT_VERIFIED |
| agent status dispatch | local `/host` envelope | Native | same case | GPUI window: `scripts/ci/protocol-ready-native-window.mjs` (opt-in) launches `pero-native` built with `--features native,protocol-ready-harness`. Envelopes enter the running process's `NativeApps.serve` via the env-gated local loopback (`PERO_PROTOCOL_READY_NATIVE=1`), **not** via the Wry webview `pero-app` scheme from an App frame. Real `pero-host` behind the same agentrun shim when available. Release builds use `--features native` only (harness module absent). CI cargo `native_shell_dispatches_protocol_ready_agent_envelopes` remains adapter-only | NOT_VERIFIED |
| agent start | local `/host` envelope | Electron, Native | `agent-start-stays-local`, `remote: false` | Same workbench / GPUI window paths above; start forwards to Host `agentrun` on `/host/app-agent`; Host agentrun answered by shim; no client API call | NOT_VERIFIED |
| unknown operation | local envelope | Electron, Native | `unknown-operation` | both adapters return `unknown_operation` | NOT_VERIFIED |
| scoped login | remote HTTP | browser | corpus `scoped-login` | Production binary `GET /api/client/v1/me` with project client token; role `client`; no operator token in body | NOT_VERIFIED |
| Paper read | remote HTTP | browser | `paper-read`, `paper-reopen`, `wrong-project` | Production `PersistedPaper`: import minted `rev_…`, owner `pero-paper`, local project = shared project; reopen after binary restart kept the same digest | NOT_VERIFIED |
| PDF pick and import | remote HTTP | browser | `pdf-import-once`, `path-handle` | Production desk: handle → upload → finalize; second finalize `created: false`; browser page on same origin as API (no CORS preflight) | NOT_VERIFIED |
| run observe | remote HTTP | browser | `run-observe`, `run-disconnect`, `run-replay`, `run-gap` | Production research Run: `consumerClosed` → `transport_abort` / `effect: none`, Run stayed `queued`; cancel receipt survived process restart as `duplicate` / `effect: none`. Harness soft-fails only a first observe when the Run is absent (HTTP 404 + outcome `unknown`) | NOT_VERIFIED |
| research run dispatch | remote HTTP | browser | corpus `researchDispatch` | Production `POST /api/client/v1/projects/lab/runs/dispatch` with enrolled Worker; same request id → same Run; changed prompt → conflict; never-enrolled machine → `no enrolled machine` | NOT_VERIFIED |
| operator route | remote HTTP | browser | `operator-route`, `missing-token` | Client token on `/api/v1/*` → 401 invalid operator credentials; missing token → 401; OPTIONS on `/api/client/v1/me` → 401 without ACAO | NOT_VERIFIED |

Android Chrome and WebView are the same NOT_VERIFIED column. No physical iPad or Android was attached on this Mac Studio run. Desktop Chromium against localhost is Actual execution only, not Real device.

## What ran here

- Production binary (earlier live pass on prior branch): disposable Postgres and `pero-server` under a per-run temp data home. No TLS (localhost secure context only).
- Client enrollment via `POST /api/client/v1/workers` with capability `lab/repo/fixture` before browser dispatch.
- Browser page `http://127.0.0.1:8787/web/protocol-harness/index.html` (production handler + community CSP). Inline script moved to `page.mjs` so `script-src 'self'` allows the harness.
- `go -C server test -count=1 ./internal/httpapi -run 'TestProtocolReadyCorpus|TestProductionServerKeepsAPaperAndARunReceipt|TestBrowserDispatchesRemoteResearch'` with `PERO_TEST_DATABASE_URL` pointing at the disposable DB.
- `node --test scripts/ci/protocol-ready.test.mjs`
- `node --test scripts/ci/protocol-ready-shell.test.mjs` (production `DesktopApps.serve`; Host/agentrun faked)
- Opt-in bare Electron: `node scripts/ci/protocol-ready-electron-shell.mjs` (throwaway main; not Pero workbench)
- Opt-in Pero workbench Electron: `node scripts/ci/protocol-ready-electron-product.mjs` — `index.ts` + sidebar / Prepare environment open of paper-agent (no synthetic iframe); Host agentrun shim; per-run evidence. The run narrows `PERO_BUILTIN_APPS` and `PERO_REQUIRED_APPS` to `paper-agent` in an isolated `PERO_DESKTOP_DATA_DIR`. With `PERO_TEST_HEADED=1` the `Pero · Workbench` window is visible. The Host shim closes `pero-host` stdin on exit, and the run fails if any process from its run dir is still alive afterwards
- Opt-in GPUI window: `node scripts/ci/protocol-ready-native-window.mjs` — `pero-native` with `protocol-ready-harness`; loopback into `NativeApps.serve` (not Wry App-frame fetch); Host agentrun shim; CGWindow proof
- `node scripts/cargo.mjs +nightly-2026-10-28 test -p pero-ui --features native --lib protocol_ready`
- `node scripts/cargo.mjs +nightly-2026-10-28 test -p pero-ui --features native,protocol-ready-harness --lib protocol_ready`
- `pero-native` built with `--features native` only: harness symbols absent; with `native,protocol-ready-harness`: present. Release/package scripts stay on `native` only.

Normal CI stays the existing `go test` job and `node --test scripts/ci/*.test.mjs` (includes `protocol-ready-shell.test.mjs`; does **not** include the window scripts). No new device lane and no timeout change. Physical-device checks and the opt-in window scripts stay manual.

## Legacy exceptions

Desktop, Native shell, and existing domain Apps may still import Electron or a host bridge for routes that are not in this migrated set. The fitness check covers `web/protocol-harness` and refuses `electron`, `capacitor`, and `preload` there. It does not fail the repository for those older call sites. Insights, connectors, automation, and direct host-agent routes stay on their current shells. `server/cmd/server` now installs `PersistedPaper` when the database is open. A nil importer still leaves the device routes unmounted.

`remoteAllow` is `paper.read`, `run.observe`, `run.dispatch`, `device.files.pick`, and `device.files.transfer`. `run.dispatch` is the control-plane create and dispatch route. It is not `agent/start`. Inventory rows marked `local_only` or `privileged`, including `agent/start`, `agent/cancel`, `agent/retry`, `agent/prepare`, `agent/terminal`, and `connectors/secret.set`, are refused as remote grants.

Public SDK names `readPaperResource`, `observeRun`, `dispatchResearchRun`, `interpretDevicePick`, `planDeviceTransfer`, and `capabilityOutcome` stay in `packages/app-sdk/test/contracts/public-exports.json`.

## Gaps

- Safari on iPad, and Android Chrome or WebView, have no physical-device record. Plug in an unlocked device that trusts a TLS cert in front of the production binary, then repeat Phodal-Studio step 1–2.
- Dispatch selects a Worker that is already enrolled. This record does not pair a browser to a machine. No enrolled machine, a machine that is only online, an incompatible or disabled machine, and a busy machine fail before a new Run is inserted. Closing the page does not cancel the Run.
- The production binary mounts device routes when the database is open. A nil importer still leaves them unmounted.
- The production desk drops PDF bytes after a successful import. The in-memory harness owner can still keep its copy. The domain row keeps the bytes.
- A same-digest retry after the handle expires stays follow-up. Cancel overlapping finalize is reserved on the upload and does not report success.
- The SDK still accepts a nonempty `path` that does not contain a slash. The HTTP finalize and handle registration refuse a path field. Native pick refusal of every nonempty path is the Rust contract.
- Version negotiation is the SDK snapshot. The HTTP routes do not carry a second protocol-version field; an unknown route is absent.
- Native window harness uses a compile-gated loopback into `NativeApps.serve`, not an in-webview `fetch` through Wry's `pero-app` custom protocol. Real-device rows remain NOT_VERIFIED.

## Phodal-Studio

1. Start the production binary, not the harness listener: `PERO_DATABASE_URL=… PERO_OPERATOR_TOKEN=… PERO_PROTOCOL_ROOT=$PWD go -C server run ./cmd/server`. Put TLS in front of that process so the page and the API share one HTTPS origin with a certificate the device trusts. `crypto.subtle` does not run on a plain HTTP LAN address. localhost on the same machine is a secure context; an iPad is not that machine. Create a project client. Enroll a Worker with the existing device flow before opening the page. On a physical iPad, open `https://<that-name>/web/protocol-harness/index.html`. Leave Origin as that page. Set Owner to `pero-paper`, Local project to the shared project id, and the project client token. Submit the fixture PDF, then a different PDF under 32 MiB. The first seeded Paper may be missing; each import returns a `rev_` id, and the second id differs. Use Dispatch run with that enrolled Worker and a fresh request id. Repeat the same request id and confirm the same run. Change the prompt under that id and confirm the conflict. Close the page and confirm the Run is still queued or running. Then cancel from the page's status path, or POST one cancel observation with a fixed request id and input hash. The page's status calls confirm `transport_abort` and `duplicate`. Those status calls do not create a receipt. Restart the binary. POST that same cancel body again and confirm `duplicate` with effect `none`. Confirm no operator token and no `OPTIONS` preflight. A machine that was never enrolled is not a successful dispatch.
2. Repeat that page on Android Chrome, then in the Android WebView shell if one is installed. Record each as its own row. A desktop Chrome window does not fill either row.
3. On Electron, run `node scripts/build/source-parsers.mjs` then `node scripts/ci/protocol-ready-electron-product.mjs` against a built workbench (`desktop/dist/main.cjs`) so `agent-status` and `agent-start-stays-local` go through the Pero window's `DesktopApps.serve` on `/host/capability` → `/host/app-agent` from the workbench-opened paper-agent iframe (sidebar click; Prepare environment when gated). The bare `protocol-ready-electron-shell.mjs` remains an adapter check only. On Native, build `pero-native` with `--features native,protocol-ready-harness` and run `node scripts/ci/protocol-ready-native-window.mjs`. Confirm start stays on `/host/app-agent` and does not appear on the client API.
