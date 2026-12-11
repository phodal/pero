# Pero Desktop

## Local Apps preview

Run `npm run dev:apps` from the repository root to build Desktop and open
Virtual Cell. The first build installs its pinned frontend dependencies when
missing. Python 3 must be available; `PERO_APP_PYTHON` may select a trusted local
interpreter. This preview uses `target/apps-preview`, separate from your normal
Desktop profile. Close its window to stop the preview.

The normal Desktop also includes **Apps**: open Virtual Cell, or install a
built App directory and enable it. Disable stops its backend; removing an App
retains its data. [App package contract](../../apps/README.md) and
[verification](../../docs/fitness/apps.md) describe the supported scope.

Electron loads the shared GPUI Web/WASM workbench. The isolated renderer has no
Node.js access. A bounded preload bridge connects it to `pero-host --stdio`.
The Rust Host uses the official ACP SDK to supervise one Agent process per live
conversation. Closing the app closes those processes.

## Run

Requirements: Node.js 22.12+, Go 1.27.3 for the bundled harness, Rust stable and
nightly-2026-10-28, and the local
gpui-kit checkout at snapshot `e97fe43` (0.11.0). Keep this checkout outside Pero
and use LF source files, including on Windows (clone with
`git -c core.autocrlf=false clone ...`). The pinned source patches require exact
source context; an existing CRLF checkout should be replaced by a fresh LF clone,
not modified underneath an active build.

```sh
npm ci
node node_modules/electron/install.js
rustup toolchain install nightly-2026-10-28 --profile minimal --target wasm32-unknown-unknown
export PERO_GPUI_KIT_PATH=/absolute/path/to/gpui-kit
npm run dev
```

The full Workbench build prepares the Reader and Content Worker bindings once.
It bundles the standalone Reader entry from those bindings and passes the
Reader directory to the Apps that embed it. The Electron release package uses
the same sequence with optimized Wasm. `npm run build:apps` can still build the
Reader when it runs by itself.

Font binaries are generated and ignored by Git. `build:wasm` first reuses
validated fonts from `PERO_FONT_DIR` or the Kit checkout, then cached sources;
missing sources download from checksum-pinned URLs. See
[font preparation](../web/public/fonts/README.md) for offline setup and the
optional cached Python/fontTools toolchain.

The maintainer checkout detects `../../test/gpui-kit` automatically. The Cargo
wrapper copies Kit into the content-addressed `target/patched-dependencies`
cache before applying the tracked source patches. The root Cargo workspace
excludes `target`, preserving Kit's inherited workspace dependencies. The original
Kit checkout remains unchanged. In `.pero-build/patched-dependencies`, outside
Cargo's artifact cache and excluded from its workspace, the wrapper prepares
the official-engine Kit and fetches the pinned
[official GPUI](https://github.com/zed-industries/gpui) commit and rebinds
Kit's rendering dependencies to that checkout. Native and Web use that same
GPUI core, and the tracked [IME patch](../../scripts/build/patches/gpui-pre-web-0.3.14-ime.patch)
still applies to the Web backend. Use the repository Cargo wrapper for
`--locked` builds so the lock resolves those prepared sources. See the
[migration plan](../../docs/exec-plans/2026-12-10-official-gpui.md) for compatibility
notes and the remaining platform gates.

After `npm run build:wasm && npm run build:web`, run `npm run test:ime` for
the actual Electron/Wasm keyboard and composition regression. It covers the
IME boundary key before `compositionstart`, successive Chinese words, editing,
shortcuts, and Chromium composition confirmation/cancellation. The user also
confirmed the local macOS Simplified Chinese Pinyin fix on 2026-10-29; see the
[incident record](../../docs/issues/2026-10-29-web-pinyin-leading-characters.md)
for the verification scope.

## Agents and conversations

Choose **New task**, an installed Agent and a workspace. Enter sends;
Shift+Enter inserts a new line. Context adds user-selected text files through a
native file chooser. The Agent and workspace are fixed once connected.

| Agent | Local adapter | Setup |
| --- | --- | --- |
| Pero (DeepSeek) | Built-in `agent/harness/go` ACP executable | Default for a fresh profile. Configure `DEEPSEEK_API_KEY` in `.env`. |
| Codex | Project dependency `@agentclientprotocol/codex-acp` 2.3.0 | `npm ci` installs the official [Codex ACP adapter](https://github.com/agentclientprotocol/codex-acp) and its locked Codex CLI. Authenticate Codex, then select a model offered by the Agent. |
| Claude | Bundled `@agentclientprotocol/claude-agent-acp` | Authenticate Claude using its supported local login. |
| Grok | `opencode acp` | Install OpenCode and configure xAI authentication. The registry selects `xai/grok-code-fast-1`. |

Installed means an adapter executable was found; it does not establish provider
authentication. Advertised Agent login methods are explicit actions. Terminal
login methods are displayed but require login in a terminal. Authentication
does not automatically resend a failed prompt.

The built-in Codex and Claude entries run this project's installed adapter
`dist/index.js` with Node, avoiding npm shell shims on Windows. Electron supplies
its Node runtime; standalone development Hosts use Node from PATH. Packaged
builds use their bundled adapter scripts. Codex does not fall back to a global adapter. Run
`node_modules/.bin/codex login` for the installed CLI's supported login flow.

The built-in harness starts a compiled Go binary, without npm, `go run`, model
catalog requests or a login subprocess during preparation. `npm run build:harness`
builds it for development; the normal build includes it and packaging compiles it
into `bin/pero-agent-acp`. After building, `npm start` launches existing outputs
without rebuilding Wasm or Apps. Saved Agent preferences take precedence over the
first-run default.

In Workbench, open **Settings → Built-in Agent** to set the API URL, model and
API Key. The key field stays masked; leaving it blank preserves the existing key.
Save encrypts the key with Desktop system storage and writes through Host runtime
settings. Saved settings override dotenv and exported values, and apply to new
conversations without restarting Desktop. Remove key requires a second click and
persists an explicit empty credential, so dotenv does not silently restore it.

Development reads the checkout `.env`; installed Workbench and App Products read
`.env` in their own user-data directory. `PERO_ENV_FILE=/absolute/path/.env`
selects another file. Only `DEEPSEEK_API_KEY`, `DEEPSEEK_BASE_URL` (default
`https://api.deepseek.com`) and `DEEPSEEK_MODEL` (default `deepseek-chat`) are
loaded; exported variables override file values. Restart Desktop after editing.
Dotenv credentials are never included in a distribution or sent to the renderer.
Harness sessions live beside runtime settings under `harness/sessions`; native
file/shell access uses the conversation workspace and ACP approval. Shell tools
are enabled on Unix; Windows needs separate explicit sandbox configuration.

Optional adapters live in ignored `agents.local.json`, or a path supplied with
`PERO_AGENTS_FILE`.
An entry with an existing ID replaces that built-in entry. `model` is optional;
omit it to retain the Agent's default. Configuration values and credentials are
kept in the native process, never sent in the public Agent list.

Messages retain GPUI Markdown entities. Text deltas are coalesced before document
updates. Tools appear as compact, expandable rows; adjacent read/search/fetch
calls share one summary. Permission requests and failure reasons stay visible.

History is saved in the app's user-data directory (`sessions.jsonl`). Renderer
reload reconstructs live conversations; restarting the app reopens history as
read-only, without automatically resuming or replaying Agent work. Installed
Apps, their domain data and runtime settings live under `~/.pero` (`apps`,
`app-data`, `config/runtime-settings.json`). The shared Python environment is
`~/.pero/environment/pero-default`. Temporary overrides: `PERO_HISTORY_PATH`,
`PERO_SETTINGS_PATH`, `PERO_APPS_ROOT`, `PERO_DESKTOP_DATA_DIR`.

## Verification

Suite map and screenshot paths: [tests/README.md](../../tests/README.md). Commands: [fitness](../../docs/fitness/README.md).

```sh
npm run check
npm test
npm run test:e2e
# Opt-in: uses the local Codex login and makes one real model request.
npm run test:e2e:real
```

Desktop E2E uses hidden Electron windows by default while retaining the real
preload/IPC, GPUI and Host. Set `PERO_TEST_HEADED=1` for explicit foreground
acceptance. Run suites sequentially; Linux still needs X11/Xvfb. Background
launch details and the isolated-display command are in [tests/README.md](../../tests/README.md#后台桌面测试).
See [provider verification](../../docs/fitness/acp-provider-verification.md) for
actual Codex/Claude replies and the outstanding Grok authentication check.

**Public contributions** connects published work to local ACP sessions and draft
PR submission. **Remote tasks** remains the separate Task/Run/Worker path backed
by the Go service below. A persistent local Desktop daemon, notarized packaging
and physical macOS IME acceptance remain separate. `npm run dev:web` renders the
same UI without the native Agent/remote bridge.

## Contribute on this computer

1. Open **Tasks**, choose **Sign in with GitHub**, and return from browser consent.
   New GitHub accounts can browse **Public contributions** without a private
   project grant or Worker assignment. Only GitHub-backed published tasks appear.
2. Select a task and **Claim** it. Choose your installed coding Agent, then
   **Start on this computer** and select a parent folder. Pero clones into its own
   task directory and creates a `codex/pero-…` branch; existing checkouts are untouched.
3. Use the normal coding conversation, authentication, permission and Stop
   controls. The Agent receives the public requirement and frozen source revision.
4. Return to the contribution and choose **Review changes**. This shows actual
   tracked and untracked changes. A later edit requires another review.
5. Choose **Commit, push and create draft PR**. Pero uses your authenticated
   GitHub CLI, forks when needed, pushes the branch, creates or finds the draft PR,
   and registers its URL and commit with the task. A failed registration preserves
   the PR and exposes **Retry linking PR**. Submission stays pending maintainer review.

No source checkout is needed before starting: select a save folder and Pero clones
the public repository and creates a task branch. Git and an authenticated coding
CLI are required for coding. GitHub CLI (`gh`) is required only for PR publication.
Install it from [cli.github.com](https://cli.github.com/), then run
`gh auth login --hostname github.com --git-protocol https` in any terminal directory
and check changes again in Pero. The setup link is available before cloning;
missing installation or login is shown after workspace preparation. Set
Git's `user.name`/`user.email`. GitHub identity login does not authenticate the
model or grant `gh` repository access. Setup errors keep the workspace available.

The public requirement and branch binding are persisted in the prepared
checkout. After restarting Desktop, select the task and the same parent folder
to recover it. A changed public goal cannot silently relabel old work. Creating a
PR is explicit; viewing, claiming and coding do not publish or award acceptance.

`npm run test:contribution` exercises real Electron, Host, PostgreSQL and Git with
local OAuth/GitHub and file-writing ACP fixtures. Requires an isolated
`PERO_TEST_DATABASE_URL` and the current development build. Set
`PERO_CONTRIBUTION_REAL_AGENT=1` to use your authenticated Codex and actual tools
in the disposable repository; GitHub publication remains a fixture in that test.

## Remote tasks

The default Task Center is `https://app.openpero.com`. For this service, leave
the URL at its default and enter your project-scoped Pero client token. Existing
saved connections and explicit disconnects retain priority. See the
[deployment runbook](../../deployment/task-center/README.md).

Start the [Go control plane](../../server/README.md) with PostgreSQL and provision a
project-scoped client token. In Desktop, open **Remote tasks**, enter the service
URL and that token in the connection form, keep **Project client** selected, and
choose **Connect and save**. Use an HTTPS origin; loopback HTTP is allowed for local development.
This is a Pero client token, not a GitHub personal access token. Repository
bindings, provider credentials and optional ROADMAP intake are configured on the
[Go service](../../server/README.md#github-issue-intake).

The connection survives an app restart and reopens Remote tasks. URL and access
mode use the runtime-owned preferences; the credential is encrypted by the OS
credential store. If that store is unavailable, unlock or enable it and reconnect.
**Disconnect** persists the disconnected state, including across restarts.
Environment-only setup remains supported with `PERO_CLOUD_URL` plus
`PERO_CLIENT_TOKEN` or `PERO_OPERATOR_TOKEN`. A saved connection takes precedence;
a saved disconnect prevents environment fallback. Client authority never falls
back to an operator token. Credentials are excluded from renderer diagnostics and
the local Host environment.

Open **Remote tasks**. Clients see **Available / Mine / All**, claim an idle Task,
and choose **Execute**. These ownership filters cover loaded pages; scrolling
the list loads further pages. **Issues / ROADMAP** and tag filters run on the service before
pagination. Issue labels and ROADMAP inline tags appear as selectable tag chips;
nested ROADMAP items retain their parent link and heading path.
Only the claim's owner can execute/cancel it or release an idle claim to another
client. These are Pero client identities and claims, not GitHub login or assignee
changes. Provisioning instructions are in the
[server setup](../../server/README.md#client-identities-and-shared-tasks).

Operators can **Sync sources** from configured repositories and see their manual
or label-gated automatic dispatch policy. Imported Tasks link to the source Issue
or a commit-pinned ROADMAP line. ROADMAP intake is opt-in and always creates drafts;
Issue auto-dispatch policy does not execute ROADMAP items.
Closed sources block new work; changed sources keep the saved goal frozen and
require the indicated refresh/review step. Independent verification and GitHub
writeback are separate operations.

Operators can also create a draft with its project, allowed workspace key,
Agent ID and completion criteria, then choose **Dispatch**. A provisioned
[independent Worker](../../crates/pero-worker/README.md) for that project receives the
Run even if Desktop subsequently closes. Agent choices are identifiers to resolve
on the Worker; local installation does not establish remote availability.

The view polls durable task state and recent events, supports task pagination,
and marks a truncated event tail explicitly. Stop requires confirmation and stays
pending until the Worker acknowledges. `reconcile` prevents redispatch while
execution effects or cleanup remain unknown. Execution completion is distinct
from independent verification and acceptance.

Build and exercise the complete local protocol path:

```sh
npm run build
npm run build:worker
PERO_TEST_DATABASE_URL='postgres://.../pero_test?sslmode=disable' npm run test:remote
```

This launches real Electron, Go, PostgreSQL and a separate Rust Worker using an
ACP fixture. It checks UI create/dispatch/progress/cancel, server restart recovery,
connection errors, language, dark/narrow layouts and credential exclusion. It
does not deploy a service to openpero.com or certify a real model provider.

`PERO_TEST_DATABASE_URL='postgres://.../pero_test?sslmode=disable' npm run test:github`
adds the read-only GitHub fixture, two project-scoped Desktop clients, claim
conflicts/handoff and automatic dispatch to the same real local service/Worker
path. Fixture checks do not establish public GitHub or real-model acceptance.

The connector and saved-connection checks use the existing `npm run build`
outputs. They do not need a Worker or model login:

```sh
npm run test:remote-settings
PERO_TEST_DATABASE_URL='postgres://.../pero_test?sslmode=disable' npm run test:connector
PERO_TEST_DATABASE_URL='postgres://.../pero_test?sslmode=disable' npm run test:connector:live
```

`test:remote-settings` uses real Electron, the OS credential store and Host writes
against a local HTTP fixture; it needs no Go service or database. It checks
encrypted persistence, restart, client authority, disconnect and recovery errors.
`test:connector` needs Go and an isolated PostgreSQL database, then drives the real
Desktop connection form against a local Go service with GitHub/ROADMAP fixtures.
It checks source counts, filters, hierarchy, scoped visibility and restart.
`test:connector:live` uses that same local service and Desktop against read-only
public `phodal/pero` data at `api.github.com`, so outbound access and available
public API quota are required; no GitHub token is needed. Its counts come from
the observed repository snapshot. Both connector tests import without execution
or GitHub writes. These checks verify a local setup; openpero.com has not been
deployed by them.

### GitHub sign-in

In **Tasks → GitHub Connector**, choose **Sign in with GitHub**. The system
browser opens the configured service, completes GitHub login, and asks to connect
Desktop. Choose **Open Pero Desktop** to return. No token copying is required.
The connection is saved through the existing OS-encrypted runtime settings.
The access-token form remains available for operator-provisioned connections.

GitHub sign-in does not assign private project or Worker access. An unprovisioned
account can use Public contributions with its empty private-project scope; the
operator grants private projects separately. The current
`phodal` GitHub identity is provisioned for project `pero` on app.openpero.com.

For local macOS URL delivery, run `npm run build` then
`npm run build:macos-dev`. Open `target/local/Pero.app` before signing in. This is
an ad-hoc-signed development bundle referencing the checkout; it is not a portable,
notarized distribution. Other OS protocol registration has not been accepted.

Run `npm run test:desktop-login` with an isolated `PERO_TEST_DATABASE_URL` and,
if necessary, `PERO_CHROMIUM_PATH`. It exercises Go/PostgreSQL, a local OAuth
provider fixture, Chromium consent and Electron's native callback event, encrypted
saving, restart, cancellation and wrong/repeated callbacks.

### Native GPUI preview

Run `npm run dev:native` while editing the workbench. It builds the Go Harness,
connector bridge/worker, Rust Host/Worker and `pero-native` before opening the
window. It watches the shared UI, runtime, Host, Harness, connector sources and
locales; each rebuild refreshes the runtime dependencies before restarting the
preview. Close the window to stop. A failed rebuild leaves the current window
open. Use `npm run dev:native -- --build-only` to build these dependencies without
opening a window or starting watchers.

`npm run build:macos-native` still writes the release bundle at
`target/native/Pero.app` and refreshes its checkout's debug Harness adapter.
This preview reuses the GPUI workbench and Rust
Host without Electron, Chromium or Wasm; embedded Web/App content uses Wry/WebKit. Local ACP sessions use the
existing installed adapters and model authentication. Preview history and
preferences are isolated under `~/.pero/native-preview`; they do not overwrite
the Electron profile.

This is a development preview: it references the checkout's Host and adapters.
It is not yet a portable release. GitHub sign-in opens the system browser at the
service's `/connect/desktop` page. While this preview's app bundle is running it
registers `pero://`, exchanges the callback, and loads cloud tasks for this
process. Claim, release, dispatch, cancel, and an operator's create or source
sync use the same cloud routes as Electron. Opening a task source, a pull
request, or GitHub CLI help follows the canonical GitHub page. On macOS, native
Cloud and device credentials use the OS keychain separately from the Electron
profile. Other native platforms report credential storage unavailable. Preparing
a local contribution workspace is still not connected. Embedded App panels now
use the Host App runtime and native WebView; see [Native App verification](../../docs/fitness/native-apps.md)
for the accepted workflows and remaining limits. Native cross-platform packaging
remains unverified. See [native verification](../../docs/fitness/native-preview.md).

### Portable Native macOS package

`npm run package:macos-native` writes `target/native-package/Pero.app`
and `Pero-macos-arm64.dmg`. This distribution bundles the Rust Host,
Worker, Apps, connector helpers, ACP JavaScript adapters and checksum-pinned
official Node 22.23.4. It resolves resources relative to its installed executable;
the source checkout and a system Node installation are not required. Native
data lives in `~/.pero/native`, separately from Electron and the local preview.
Python App environments are prepared on first use; coding CLIs and their login
remain user-installed. Native cloud contribution workspace preparation remains
unavailable. Builds use ad-hoc signing by default. Set
`PERO_MACOS_SIGN_IDENTITY` to a Developer ID Application identity to sign both
Native and its Computer Use app. This build does not notarize them.
Copy both `Pero.app` and `Pero Computer Use.app` from the DMG into the
same Applications directory.

Release CI builds Native and Electron as separate macOS assets of the same
prerelease. Both must pass their actual packaged launch checks before publication.
`node scripts/release/native-smoke.mjs` checks a copied Native App outside the
checkout with a clean home and no system Node in PATH.

### Native development packages (Electron)

`npm run package:desktop` packages for the current machine: macOS DMG, Windows
portable ZIP or Linux portable tar.gz. Extract portable archives before launching
`Pero.exe` or `pero`. Linux desktop installations must provide Electron's usual
system libraries; these archives are not an OS dependency installer.

GitHub Release builds Electron for macOS, Windows and Linux, the portable Native
macOS DMG, and the standalone Virtual Cell App. Publication waits until every
product check succeeds. The standalone App bundles Python and needs no source
checkout, coding CLI or GitHub CLI. Current verification limits and artifact
names are in [release products](../../docs/fitness/release-products.md).

Run `npm run package:macos` on the target Mac architecture. This builds release
Wasm, optimizes it with pinned Binaryen 132, and packages the release Rust Host,
Web assets and Electron into `target/package/Pero Electron.app`. Unlike `build:macos-dev`,
this bundle contains its resources and does not link to the checkout. Settings
and history remain in the normal user data directory.

The package retains English and Simplified Chinese Electron locales. GPUI embeds
catalog fonts, with system canvas fallback for other Chinese text; duplicate
public font binaries are omitted. ACP JavaScript adapters are included, while
Codex and Claude native CLIs are not. Install the desired CLI on the machine and
make it available on PATH (including `/opt/homebrew/bin` and `~/.local/bin`), or
supply the existing custom Agent configuration. Electron supplies the adapters'
Node runtime. Model authentication remains with the user's Agent installation.

`target/package/size.json` reports uncompressed App bytes and compressed DMG bytes
separately. Packaging fails if `Pero-macos-<arch>.dmg` is 160,000,000 bytes or larger.
The App itself exceeds that limit because Electron includes Chromium. The bundle
is ad-hoc signed and signature-verified; it is not notarized.

Run the existing conversation suite against the actual package:

```sh
PERO_PACKAGED_EXECUTABLE="$PWD/target/package/Pero Electron.app/Contents/MacOS/Pero" node tests/e2e/workbench.mjs
```

This starts outside the checkout with an isolated profile and the ACP fixture.
It checks streaming, cancellation, permission requests, history replay, Chinese
input, language switching, dark mode and narrow windows. It does not prove a real
model response or native macOS deep-link delivery. On macOS this fixture uses
`--use-mock-keychain` to avoid OS permission dialogs; real keychain persistence
requires the separate credential suite and is not established by this check.

## First-run connection and local execution

A fresh profile can connect its Cloud account in the welcome flow or skip to local
chats. Enable this device once by selecting a granted project, workspace key, local
folder and installed ACP Agent. Worker credentials are separate from sign-in and
are saved with OS encryption. Enabled configuration is restored for the same
account on later launches; Stop and attention states require explicit Resume.
Managed local execution stops when Desktop exits. Independent `pero-worker`
installations keep their own lifecycle.

The service must include migration 014 and the enrollment endpoints described in
[ADR 0010](../../docs/adr/0010-desktop-worker-enrollment.md). A new GitHub user with no
project grant can sign in and use local chats, but cannot enroll a project Worker
until granted access. See [local-execution verification](../../docs/fitness/local-execution.md)
for the exact local fixture acceptance boundary.

### Computer Use

`npm run build` includes the source-built native helper (macOS 13+, Windows, Linux X11); rebuild it separately
with `npm run build:computer`. The native dependency source is checked in under
`agent/use/computer/vendor/point/`, with provenance in `agent/use/computer/SOURCE.json`.
Building requires no Point checkout or repository credentials.

Open Settings → Computer Use and enable the switch. On macOS, check the two OS grants.
Use Open permissions for the application that launches Desktop. macOS may
require a full quit/reopen after granting Accessibility and Screen & System
Audio Recording; macOS 27 also labels access under Device Control and Data
Access. Preflight is advisory, so an observed window is the actual access check.

In Pero, open each of the two macOS privacy panes from the Computer Use
settings. Drag `Pero Computer Use.app` into each permission list and enable it.
**Show Helper in Finder** opens the same signed bundle for the system list's
Add fallback. Grant access to this helper so the launched worker receives it.
Refresh the Pero settings after granting, and quit and reopen if macOS requests it.

Ask the selected Agent to operate an application using `computer_use`. The
Agent lists targets, observes the selected window, sends typed input and
observes again. Existing Agent approval applies. Stop is available in Settings
or with Command/Ctrl+Shift+Escape; it disables Computer Use until re-enabled. Chat Products expose these controls in their
Computer Use menu. Supported observations and action/delivery pairs come from
the selected platform. Windows keyboard input requires a focused UIA element;
Linux provides X11 pixel/foreground input with text from its current keymap.
Pure Wayland is unsupported. See the [platform matrix](../../agent/use/README.md).

`npm run test:computer` covers contracts, process/MCP failures and actual
Electron settings. `npm run test:computer:native` opts into the owned AppKit
window test; it posts real native input and requires effective OS grants.
`PERO_COMPUTER_AGENT=1 node tests/e2e/computer-agent.mjs` separately checks a
real Codex status call. Add `PERO_COMPUTER_AGENT_NATIVE=1` to verify a real
model operating the owned AppKit fixture. On Linux, `npm run test:computer:linux`
runs an owned Tk window under Xvfb (requires python3-tk, xauth and x11-utils).
See [verification and current limits](../../docs/fitness/computer-use.md).
