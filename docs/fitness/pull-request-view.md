# Pull request content and shared link routing

2026-11-07, macOS arm64 development builds. Base `master` is `1f61064d`;
implementation is on `codex/pull-request-view`. Research:
[Cursor PR View](../../research_notes/cursor-pr-view-implementation.md) and
[all 22 registered content kinds](../../research_notes/cursor-content-view-capabilities.md).

## Delivered behavior

GitHub PR links open a retained `WorkspaceItem::PullRequest` with Changes,
Description, Commits, Checks and Reviews. The shared GitHub CLI seam performs
read-only GET requests; existing local `gh` authentication owns access. No token
is copied into the renderer. Refresh retains the snapshot, selected file and
unaffected sections when a new request fails. Large file lists scroll within
180px so the selected diff remains immediately accessible.

Completed conversation turns discover the branch PR in the original workspace.
A new discovery creates a background tab without changing the active content.
Navigation owns identity, deduplication, focus, closure and checkpoint recovery.
Reopening a canonical PR link reuses the content; closing it does not delete the
PR or conversation. Narrow PR/Web layouts keep content primary and offer a
Conversation action without changing saved dock preferences.

`WorkspaceLink` is the shared typed admission for Chat, document links, PR
Markdown and context references. PR links take precedence over generic HTTP(S),
which reuse the existing isolated WebDocument engine. App locations remain
App-owned; mailto opens externally. Relative file links retain their source
and existing Host containment checks. Unsupported schemes are not executed.
Standalone readers retain their existing external URL behavior.

Migration: old `open_app_link` call sites now consume `open_workspace_link`;
source-aware `ContentLink::Address` passes an admitted target inward without
revalidating it. Shared Button/feedback components, StreamText, theme colors,
Git diff parsing and the existing workspace/session owners are reused. No token
source, artwork or second tab framework was added.

## Reproduction and evidence

With the repository's configured Kit checkout and Rust toolchains:

```sh
node scripts/cargo.mjs test -p pero-contracts -p pero-ui -p pero-chat-ui
node scripts/cargo.mjs test -p pero-host
node tests/contracts/pull-requests.mjs
node tests/contracts/pull-requests.mjs --live
node tests/e2e/pull-requests.mjs
npm run check
```

Current Host, Native, Wasm, wasm-bindgen, web and Desktop builds are prerequisites
for the corresponding process/UI checks. `--live` performs public GitHub reads;
it is an explicit network opt-in. Other PR tests use local process fixtures and
an ephemeral loopback listener.

Observed results:

- Contracts: 118 passing; UI: 24 passing; shared Chat UI: 32 passing. Host:
  48 passing, one ignored. Core tables cover URL identity, stale response
  rejection, retained partial observations and background-tab focus/history.
- Host fixture contract passes read-only CLI wiring, schema validation, all
  sections and failure delivery. Public `phodal/pero#164` also passes metadata
  and all paginated sections. Pagination consumes each page's mapped JSON array;
  it does not combine the incompatible `gh --slurp` and `--jq` options.
- Real Electron passes background discovery without focus theft, actual Markdown
  link clicks, canonical reuse, close/reopen with the conversation intact, all
  five sections, failed refresh/recovery, light/dark, narrow layout and restart.
- PR-description HTTP link opens an actual isolated loopback Web engine despite
  X-Frame-Options DENY. It has neither `window.pero` nor Node `require`. Reopening
  retains the same engine and form value; the engine remains visible at 920px.
- Screenshots under `test-results/pull-requests/` were inspected: Changes in both
  themes, Description, Reviews, failure feedback and the narrow content layout.
  These are development fixtures. Captures are ignored artifacts, not committed
  binary assets. The HTML review fixture exercises multiple inline flows.
- `npm run check` passes TypeScript and generated theme/design/token, locale,
  protocol and icon checks. Native shipping-feature and Wasm builds pass.

The older `tests/e2e/web-documents.mjs` was also attempted. It stops at its first
route-switch assertion: its fixed `(90,24)` click targets the current sidebar,
not a conversation tab. The capture contains only a Web tab. It does not reach
its later legacy toolbar coordinates. This stale harness is not counted as
passing; the new PR suite verifies the affected actual Web-link flow above.

## Native observation and remaining acceptance

The actual Native window opened real public PR #164 and displayed the merged
state, 26 files, +2716, Description, Commits and Checks. Reviews exposed a real
shared Markdown crash with nested HTML in bot comments. The Kit patch scopes
nested root/paragraph identities so their inline-flow caches cannot overwrite
each other's inputs. The rich-HTML Electron flow and both builds pass afterward.

After macOS was unlocked, actual Native verification completed against public
PR #164 with source `02f2a3d1`. All five sections were inspected. Reviews rendered
and scrolled through the CodeRabbit HTML walkthrough, nested content and table.
Switching back from the other sections and refreshing Reviews completed without
crashing; Refresh returned to enabled and the process log contains no panic.
The capped list leaves the selected diff visible in the real 26-file PR.

Observed captures are `test-results/pull-requests/native-reviews-html.png` and
`native-changes-real.png`; they are ignored local evidence. The
[canonical incident](../issues/2026-11-07-markdown-html-flow-identity.md) is resolved.
This is actual macOS Native development-window evidence, separate from Electron.
No signed-package, Native light/narrow-window, Windows/Linux, physical IME or
screen-reader acceptance is claimed.

## Scope limits

Before PR publication, the branch was rebased without conflicts onto master
`f514d945`. The 222 unit tests above passed again (one Host test remains ignored),
as did `npm run check`, Host/Native/Wasm/web/Desktop builds and
`npm run test:pull-requests`. These integration checks used `43b91481`; the
earlier actual Native observations remain separately attributed above.

The first PR CI run rejected the stale Bazel npm manifest hash after the two
test-script additions. A normal `bazel test //:checks` regenerated only that
hash record and passed all seven checks; dependency locks did not change.
`bazel test --config=ci //:checks` then accepted the frozen record and reused
those seven passing results.

GitHub only; no Graphite/Origin or enterprise host admission, PR mutation,
merge, approval, inline review-thread actions or a server stream of PR updates.
Reviews include review bodies and issue discussion comments. GitHub's files API
may limit file coverage and omit patches; the view states those gaps. Text diffs
are bounded to 5000 lines. Persisted recovery saves PR identity, the subview,
the selected file and local viewed marks, then reloads current data. It does
not persist fetched snapshots or a pixel scroll offset. A viewed mark stores
the head it was recorded against and becomes stale when that head changes.
While that PR route is current, the view refreshes every 5 minutes. That
poll absorbs the snapshot: files and commits stay when the head and commit
count are unchanged, checks stay when their name, status and conclusion
fingerprint is unchanged, reviews stay when the count and decision are
unchanged, and the description is rewritten only when the body text changes.
Discovery of the same ref and the refresh button replace the whole snapshot.
The timer stops after the route changes.
A closed discovered PR stays dismissed for this Workbench lifetime; a later
process and completed turn can discover it again. Discovery failure is silent
because most workspaces have no branch PR. Private/unauthenticated GitHub UI
recovery has fixture error coverage, not a separate live private-repository run.

## Follow-up: citations, lists, reading and plans

The same branch now routes one `SourceTarget` to an existing owner: a workspace
file and line span, `pero-output://thread/tool`, `pero-terminal://id`,
`pero-changes://thread/(turn|worktree)[/path]`, an unmapped
`vscode-remote://background-composer+` file, a GitHub PR, or
`docs/exec-plans/**/*.md`. Terminal citation focuses an existing tab and does
not start a shell. Project Sources lists up to 30 pull requests for a
repository with `gh pr list`, filtered open, closed or all. When the visible
rows have more than one GitHub status they are grouped Open, Draft, Closed,
then Merged, and each row shows the relative open time from `createdAt`.
A row opens the existing PR page as a preview. Link-driven opens use preview
tabs; double-click and drag both promote that tab out of preview. The link
surface preference stays in-app unless reversed by a middle click or the
platform modifier; the explicit GitHub button still uses the system browser.
A recognized plan shows its first heading, the checkbox todo count and each
todo line. Execution submits the plan body and tells the agent not to commit
or push. Message chips and list rows for a known author show that author's
avatar from `https://github.com/{login}.png`, plus the review decision and a
blocked mark. The list reads `mergeStateStatus`. The open page reads the pull
request's `mergeable_state`, so opening it does not clear that mark. The
tooltip stays text.
Each PR subview keeps its own scroll handle for the session. The file list can
hide rows whose local mark is viewed; stale and unseen rows stay. Neither
schema stores a pixel scroll offset.

Concept tests after this alignment: contracts 126, UI 25, chat UI 32, Host
48 passed with 1 ignored, and the Host fixture contract. The fixture expects
`opened_at` on the loaded pull request and on the first listed item, plus
`review` and `blocked` on the listed items. Electron,
Native window, `npm run check`, Bazel and the public GitHub `--live` read were
not repeated. No Canvas-share, continuous remote-desktop, machine-metrics or
voice-transcript page was added: those content kinds are not workspace items,
and the isolated desktop in ADR 0019 is an execution boundary rather than a
session content view.

## Shared execution-plan step markers — 2026-12-02

Workbench's Markdown plan bar now uses the Agent Plan's `PlanStepMarker` for
numbered pending steps and completed checks. Workbench takes status and progress
from `PlanOutline`, supplies product theme colors and localized accessibility
labels, and wraps long step text. The step list scrolls within the plan bar so
long plans leave the document reader in view. The existing Execute button sends
the plan path and body or reopens the previously created conversation.

`node tests/e2e/plan-step-marker.mjs` is the re-runnable suite for that
behavior. It launches Electron at 1000 × 788 over a temp workspace and a
scripted ACP peer, and fails on any renderer error. Workbench has no Open File
entry point since `4455054d6` removed the general editing commands, so the suite
opens each plan through the same Host `documents`/`open` command citations
issue. It pins the plan snapshot (path, title, done/total and every step row)
and the painted plan-bar, row and Execute bounds, then checks at the surface:
a long step wraps and stays taller than a one-line step, reopening changed
Markdown moves progress from 1/2 to 2/2 without a new document, Execute sends
the exact reopened prompt over ACP and a second Execute reuses that
conversation, and a 50-step plan scrolls to the last step and back while the
reader keeps its bounds and document identity. Receipt and screenshots:
[Electron](../../test-results/plan-step-marker/web/result.json),
[wrapped outline](../../test-results/plan-step-marker/web/wrapped-outline.png),
[50-step end](../../test-results/plan-step-marker/web/long-plan-end.png).
The suite reads the `plan` and `planControls` diagnostics added to the
Workbench snapshot; it does not read pixels or private state.

`PlanOutline::parse` is pinned by a table test in
`crates/pero-contracts/src/source_target.rs` covering mixed markers, `[X]`,
indented steps, missing titles, empty documents and skipped malformed rows,
next to the existing prompt test. Wasm and Native Workbench builds pass.

The Native 464-character title fixture, the isolated Gallery marker crops and
the 50-step narrow-width run remain observations from the earlier one-off
scripts; those scripts are not in the repository, so only the Electron suite
above is reproducible. Native and Electron execution used scripted ACP peers.
[Gallery comparison](../../test-results/plan-step-marker/gallery/marker-comparison.png)
[Native receipt](../../test-results/plan-step-marker/native/result.json)


## Continuous reading and typography — 2026-11-13

Base `origin/master` `6b69b9c02`; isolated branch `codex/pr-view-layout` in
`/Users/phodal/workspaces/pero-pr-layout`. This increment replaces the selected
plain patch with Kit's retained continuous Diff. The optional file directory
navigates without marking files read. Explicit viewed checkboxes keep the
existing head-bound PR state. Unchanged file snapshots retain the diff entity
and document. Missing, malformed and bounded patches remain visibly identified.

The status/branch row and title precede one counted tab row. Changes statistics,
wrap, viewed filtering and directory controls share that row; the repeated
file-count summary is removed. Code follows the existing code-font setting at
the shared 12/14 compact ratio with a 12px minimum. Syntax highlighting and
word-level changed ranges come from Kit. Embedded Diff drops its extra outer
border. A retained Kit patch keeps file headers at viewport width during
horizontal code scrolling.

Commit subjects are body-size medium weight; details and SHA/author use regular
caption size with muted metadata. Checks use regular body text and 8px vertical
padding. Names wrap independently from fixed status and Details columns.
`LayoutPreferences.diff_soft_wrap` defaults true and persists through Host
settings. Old settings and explicit false are covered by the layout contract.

Observed in a rebuilt macOS arm64 Native development window using a rebuilt Host
and isolated data home, with real public `phodal/pero#228` read through `gh`:

- Changes shows five files, +9/−9, highlighted TSX/CSS and inline changed words.
  The top/right edges no longer have the extra Diff border.
- With wrapping disabled, file names, totals and viewed checkboxes remain in
  the viewport during horizontal keyboard scrolling. Directory navigation and
  explicit viewed controls were exercised. With wrapping enabled, long source
  lines wrap within the content width, including with the directory open.
- Disabling wrapping persisted to Host settings and survived a Native restart.
  Final preview was left open on Changes with wrapping enabled.
- Description, Commits, Checks and Reviews were opened. Commit bodies are no
  longer wholly bold; long check names wrap while status/Details remain aligned.
  Real bot review HTML rendered without a panic.

Inspected local screenshots under `test-results/pr-layout/`: `01-changes-light.png`,
`02-directory-horizontal-light.png`, `03-commits-light.png`, `04-checks-light.png`
and `05-reviews-light.png`. These ignored artifacts are development evidence.
The directory/horizontal capture predates the final merged tab/tool row; the
other typography captures show the final layout.

Validation: Native build and Wasm check pass. The Native-feature library suites
pass (133 contract tests and 80 UI tests). `npm run check` passes TypeScript,
generated contracts/theme/design/tokens/icons and 1219 bilingual messages.
No new Electron runtime, dark-theme, actual narrow OS-window, signed-package,
Windows/Linux or screen-reader acceptance is claimed for this increment.


## Grouped checks, review timeline and compact commits — 2026-11-13

This increment is based on PR #229 head `f0e265312` plus contracts commit
`98b22a5cc` and the accompanying UI changes. It retains the PR's counted navigation,
continuous highlighted Changes and Host-owned line-wrapping preference.

Checks now classify check runs and legacy commit statuses once in the contracts
core. The result groups distinguish attention, running, passed, skipped, neutral
and unknown. Skipped/neutral groups start closed; their entries and counts remain
available. A partial section never yields an all-passed tab label. On real public
PR #228, 22 passes and 24 skips yield “Checks completed”, not “All checks passed”.
Actual clicks collapsed the passed group and revealed all 24 skipped entries.
Long names wrapped while the outcome and Details columns remained aligned.

Reviews render independent retained Markdown entities beneath author/outcome
headers, with a quiet timeline and shared initials avatars. The original bot
HTML, code, lists and links remain intact; no generated author headings are
inserted into the Markdown. Description/diff subscriptions are kept separately
from replaceable review link subscriptions. Failed or unchanged refreshes retain
the existing bodies and section scroll state.

Commits show a medium-weight subject and muted author/SHA. A shared Collapsible
reveals the full message, including co-author trailers, only when requested.
The first real commit was expanded and closed through the Native control. The
SHA control displays seven characters and copies the full value. No per-entry
timestamps, unresolved counts or per-commit statistics are fabricated.

Verification on macOS arm64 development Native + real Host:

- Contracts: 134 tests passed; Native UI: 80 tests passed.
- Native executable build, Wasm compile check and `npm run check` passed.
- Final rebuilt light theme inspected on the three real PR #228 subviews, with
  the chat pane open (roughly 760px PR content width). Full titles, metadata,
  controls, wrapped check names and review code remained inside the content pane.
- Dark theme was inspected during the preceding iteration. The final light-theme
  captures are `test-results/pr-reading-views/04-commits-light.png`,
  `05-checks-light.png` and `06-reviews-light.png`; each saved image was inspected.
- Captures are ignored local evidence and are attached to PR #229, not committed
  binary assets. Existing baseline screenshots in the PR remain separately dated.

The isolated preview has no built Connectors service, so startup reports that
unrelated service as unavailable; the PR Host read path completed normally. No
new Electron runtime, final dark-theme capture, OS-window resize, signed package,
Windows/Linux, screen-reader or external review-link click acceptance is claimed.


Review follow-up on #229: the Kit cache-builder fixture reproduced its missing
fifth-patch ENOENT, then passed after the fixture was updated (one test). The diff
cache now associates identical patches with their head SHA so previously hidden
files are filtered again when their marks become stale. An unchanged source/head
keeps the existing viewport. Final Native library regression remains 134 contracts
and 80 UI tests; the existing viewed-mark table pins head-bound marks. This cache
correction was reviewed from current source and compiled; an actual rebased-PR
refresh is not included in the Native captures above.

## Inline discussions and Agent repair — 2026-11-14

Base checkout `8a0c5d445`, with uncommitted PR changes and separate concurrent
Project Agent work. This increment supersedes the earlier read-only discussion
scope: Changes and Reviews now share typed GitHub review threads, original
review context, reply and resolve/reopen controls. Kit Diff line/range annotations
create a discussion against the displayed head. A changed head is rejected
before publication. Outdated, file-level and missing-patch anchors retain the
original review context instead of appearing on an unrelated current line.

Host uses the existing GitHub CLI seam. GraphQL reads paginate both threads and
their comments; REST publishes a single comment without publishing an existing
pending review. Resolution uses the existing thread identity and permissions.
Confirmed publication followed by a failed readback clears the published draft
and refreshes, so retry does not duplicate the comment. Normal mutation failures
keep the draft and offer the same action again.

Fix with Agent uses the existing Composer/context admission and Agent execution
owners. It appends repair instructions and a frozen evidence chip while retaining
the existing input. The evidence includes the PR URL, base/head SHAs, file/side,
original/current line range, comments and original diff hunks. It verifies the
acknowledged repository/workspace binding and does not auto-send, switch branches,
publish a response or resolve a discussion. Context revisions have distinct IDs.

Observed development verification:

- PR core tests: 12 passed; Native-feature UI PR tests: 2 passed; existing
  Composer draft behavior tests: 4 passed. Host and Native builds pass.
- Host process/schema fixture passes thread/comment pagination, creation, reply,
  resolution, permissions, wrong-PR rejection, changed-head rejection and partial
  publication receipts. `--live` passes real public #164 reads, with no writes.
- Actual Electron window completes reply failure/draft retention and retry,
  resolve/reopen, preserves an existing Composer note, submits the frozen context
  to the ACP fixture and leaves the GitHub discussion open. The full suite also
  passes Web-link reuse/isolation, refresh failure/recovery, both themes,
  minimum-window geometry and restart. The 920px resize request reaches the
  current 1000px app minimum. Discussion bounds must fit and settle before the
  capture; `changes-narrow.png` shows cards and Viewed controls fully visible.
  Returning via a chat PR reference waits for its requested
  snapshot refresh before clicking the replacement Markdown. Its captures include
  `discussion-reply-failed.png`, `discussion-reply-and-resolve.png` and
  `discussion-fix-composer.png` under `test-results/pull-requests/`.
- Actual macOS Native window creates a line-3 discussion, retains the draft after
  a fixture publication failure, retries successfully, replies, resolves/reopens,
  and prepares a repair draft without replacing the existing input. A new Native
  fixture Agent session receives the repair request and completes its turn.
  The ACP capture contains the original discussion, reply, head SHA, file and
  original diff. Discussion status remains open after Agent submission.
- Native captures inspected: `native-discussion-publish-failed.png`,
  `native-discussion-published.png`, `native-fix-composer.png` and
  `native-agent-received.png`. These ignored local artifacts are fixture evidence,
  not GitHub publications or packaged-release acceptance.
- After the viewport correction, the final rebuilt Native window also passes
  annotation creation, typing/cancel and repair-context append while retaining
  existing input. `native-final-composer.png` records this final build.
- The UI exercise exposed and resolved the Wasm
  [PR relative-time panic](../issues/2026-11-14-pr-opened-time-wasm.md) and Native
  [accessibility autoscroll rollback crash](../issues/2026-11-14-native-pr-discussion-a11y-rollback.md).
  The shared platform clock and pinned dependency patch keep their existing owners.
  The patch-builder test passes; the upstream Rust test target is not runnable
  from the published crate because its test assets/dependencies are omitted.
- The existing [Diff viewport incident](../issues/2026-11-13-pr-diff-header-viewport.md)
  records a resize regression found by screenshot inspection. Deferred viewport
  notification fixes the stale width; nested review Diffs retain their observers.
  Both patch-builder checks and the stricter actual Electron geometry test pass.
- `npm run check`, the Desktop CI contract and `git diff --check` pass.

GitHub write acceptance uses the isolated CLI process fixture; no real GitHub
comment or resolution was published. ACP submission receipts establish context
delivery, not a real model applying a justified code fix. Signed packages,
Windows/Linux and screen-reader behavior remain unverified.
