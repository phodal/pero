---
kind: verification_report
date: 2026-11-02
---

# Local research Projects verification

Scope: [ADR 0028](../adr/0028-local-research-projects.md). This record distinguishes
implemented source and deterministic checks from actual desktop and scientific
acceptance.

## Implemented source

- Stable local research identity, title, goal, optional directory and App resource
  references live in `pero-contracts::research_project`.
- The existing runtime settings path persists
  `WorkbenchPreferences.research_projects`; missing fields restore as an empty
  list. It preserves other settings through the existing writer.
- The workbench overlays saved research entries on the existing directory/shared
  catalog and retains their shared-project association and known checkouts.
- Overview presents the goal and linked records. The existing task, source,
  execution and settings paths retain their roles.
- A Host-acquired public catalog lists Paper papers/studies and Control Lab/Lab
  experiments. Records open in their owning App. Linking, unlinking and explicit
  reference updates change project preferences, not the source objects.
- Catalog loading, unavailable objects, changed observations and read errors are
  explicit states. Catalog observations do not prove scientific validity.

## Completed deterministic evidence

- `node scripts/cargo.mjs test -p pero-contracts research_project`: two tests
  passed. They cover valid/invalid identity and text, optional absolute directory,
  supported App/kind references, stable identity across edits, relinking a new
  revision and unlinking the selected association.
- `node scripts/cargo.mjs test -p pero-runtime settings::tests::preferences_survive_restart_and_preserve_other_settings`:
  passed. The existing temp-file check covers older preferences without the new
  field and persists/reloads a research project while preserving unrelated
  settings.

- `node scripts/cargo.mjs test -p pero-ui --lib research_catalog_preserves_stable_identity_and_unrelated_workspaces`:
  passed. One value table covers title/directory changes with a stable research
  key, directory-free projects, replacement of an existing directory entry while
  retaining its shared ID, unrelated local entries, and shared Projects with
  multiple checkout aliases.

## Acceptance boundaries

An observed catalog revision identifies the public record summary returned by
its owning App. Except for paper content digests, it does not establish a
frozen full source/result version. Paper and experiment links follow the owning
App's current record. Notebook entry links instead open the exact saved revision
read-only and do not fall back to the current entry. A changed revision requires
an explicit project-reference update.

No test in the deterministic evidence above establishes real-provider Agent
execution, solver accuracy, reproducibility of a scientific claim, physical Lab
behavior, shared Cloud research Projects, packaged Desktop installation or
production deployment.

## Desktop runtime evidence — passed 2026-11-02

`node tests/e2e/research-projects.mjs` passed against isolated real Electron,
Host and the actual Paper, Control Lab and Lab backends. Synthetic papers and
unexecuted experiment plans were seeded through their existing APIs; no model,
solver or physical experiment was run.

The pointer/keyboard flow verified:

- Creating a project without a directory or account, required-name recovery,
  editing the research goal and retaining identity after renaming.
- Explicitly linking three App records, opening each exact source object, and
  retaining those objects unchanged.
- A failed settings write preserves the saved project and editor draft; retry
  after restoring the file succeeds.
- A symbolic-link directory with a trailing slash is persisted using the Host's
  canonical path, and its actual ROADMAP is loaded.
- Restart persistence, explicit stale-reference update, unlinking without
  deleting the original record, and visible missing-source recovery.
- Light/dark and minimum-window layouts. Screenshots were opened and inspected;
  renderer page errors were zero. Evidence:
  `test-results/research-projects/results.json` and the adjacent PNG files.

`node tests/e2e/local-project-start.mjs` also passed: first-run local browsing,
Overview-to-ROADMAP navigation, sidebar account entry, restart and dark/narrow
layouts remain available without login.

Wasm/web/Host/Desktop development builds, native UI compilation,
`npm run check`, the contracts/UI library tests, Host resource tests and runtime
settings persistence checks passed. Native compilation is separate from native
GUI acceptance. No installed release was rebuilt or production service changed.

## Project navigation — 2026-11-08

Base `1c938e68` with local project UI changes. The project catalog now uses the
shared GPUI list row and groups research projects separately from workspaces and
shared projects. The project header uses the shared dropdown to switch projects.
Project routes remain in navigation history. The window tab strip and its
keyboard cycling use task tabs alongside the existing pane tab behavior.

Research projects open to the goal and an action to link or open materials.
Existing paper, study and experiment links moved from Overview to Materials &
Experiments. The same link revisions, source navigation, recovery and unlink
behavior still apply. Repository and PR browsing has its own clearly named tab.
Local workspaces retain their ROADMAP path under View project tasks. The workspace
path is shown in the overview and execution body so the tab row stays in place.

The running macOS Native Preview was inspected while switching from `pero` to
`pero-ws-b`. The dropdown opened below the heading, showed the current selection
and switched directly to the target overview. The title bar had no project tabs
and the chat toggle was present. The settings and execution headers were checked
visually after moving the path into the page body.

The isolated Electron local-start flow covered keyboard switching to a second
workspace and reading its own ROADMAP without a Cloud account. It also checked
that switching to Settings keeps the tab row in place. The light menu and
narrow dark overview screenshots were inspected in `test-results/local-project-start/`.

The research Projects Electron suite passed using an isolated Python 3.12
environment with the dependencies pinned by Paper, Control Lab and Lab.
Set `PERO_RESEARCH_TEST_PYTHON_ENV` to the prepared environment root when running
`node tests/e2e/research-projects.mjs`. Synthetic records exercised association,
exact source opening, settings-write recovery, restart persistence, stale
references and unlinking. The project overview and linked materials screenshots
were inspected in `test-results/research-projects-workspace-v1/`.

The UI unit suite and repository checks passed. Scientific execution, signed
packages and other Native platforms are outside this verification.

## Project Agent — 2026-11-14

Source: `8a0c5d445844b2571c5b97e55e59fe8df9347593` plus uncommitted Project Agent
changes, in the shared macOS ARM64 checkout. Concurrent PR-viewer changes were
preserved. This work did not switch branches, commit changes, run issue GC,
change production, or replace the installed Native application.

### Implemented ownership and UI

The existing saved ResearchProject owns the persistent goal, source directory
and App resource references. `ProjectSessionBinding` on the original
`session_created` journal binds one primary ACP conversation and its delegated
children. Host/ACP retain prompts, approvals, cancellation and exact-session
loading. The existing App Agent transcript projects execution state; there is
no Project scheduler or second Task/Run state machine.

The Project overview and Project Agent tab are real GPUI entry points. The page
shows the goal, main Agent, delegated work, status, observed tool receipt count,
bounded result excerpts and original errors. Users can open the original chat,
append instructions, cancel work and explicitly request an evidence summary.
The existing shared ChatPanel provides composing and permission cards.
Summaries attach frozen execution evidence through the existing context model;
the normal user message is concise. Existing controls and theme roles are used,
with no token or component migration.

Child sessions get retained detached Git worktrees, or dedicated task
directories for non-Git projects. The primary's acknowledged permission is
applied and confirmed before the child's first prompt. Original tool IDs,
statuses and output excerpts are included in model-facing evidence, with
explicit truncation. These observations do not independently validate a
scientific conclusion.

Actual UI verification exposed and fixed two existing-owner gaps: resolving an
approval now emits a source event so a running shell no longer remains shown as
needing input, and explicit ACP load suppresses historical conversation replay
already retained by Host. Current configuration observations and new turns
remain visible.

### Completed checks

- `node scripts/cargo.mjs test -p pero-contracts project_agent`: 4 passed.
- `node scripts/cargo.mjs test -p pero-runtime lifecycle_tests`: 26 passed,
  including exact-load replay, new prompt delivery, settings, cancellation,
  authentication and the existing workspace lease.
- The existing Run transcript concept test passed with permission-resolution
  rows covering pending approvals, actual progress, cancelling and terminal
  outcomes.
- `node scripts/cargo.mjs +nightly-2026-10-28 test -p pero-host`: 58 passed;
  one existing prepared-Docker scientific test remained explicitly ignored.
- `npm run check` passed. Host, Wasm, Web and Electron development builds passed;
  `node scripts/cargo.mjs +nightly-2026-10-28 check -p pero-ui --features native`
  passed. Native compilation is separate from Native GUI acceptance.

`node tests/contracts/project-agent.mjs` passed eight Host/Harness integration
behaviors against a scripted loopback model and actual shell/Git effects:
read-only inheritance denies writes; full-access uses original approval cards;
primary MCP delegation yields isolated child evidence; follow-ups reach the
original child; missing-Agent admission can recover without an orphan
workspace; changed frozen input rejects request reuse; evidence summaries
inspect actual tool receipts; failure, signal-based cancellation and restart
preserve the original identities. Results:
`test-results/project-agent-contract/results.json`.

`node tests/e2e/project-agent.mjs` passed in actual isolated Electron, Rust Host,
Go Harness, MCP and shell with the same scripted loopback model. Pointer and
keyboard actions covered the discoverable entry, main conversation creation,
permission selection, actual child approval cards, running-to-cancelled flow,
instructions, summary, provider failure, refresh failure retaining results and
draft, and recovery. Restart restored all bindings; an explicit instruction
loaded the original ACP ID, appended the real evidence file, and added exactly
one user/assistant turn without duplicating prior messages. Renderer errors
were zero. The combined entry is `npm run test:project-agent`.

Final screenshots were opened and inspected in
`test-results/project-agent/`: `02-child-evidence.png`,
`04-running.png`, `06-evidence-summary.png`,
`06-refresh-error-retains-draft.png`, `08-narrow-dark.png`,
`approval-6.png` and `09-restored-original-conversations.png`.
The light project page retains direct row actions before long result excerpts;
the dark minimum-window page remains readable after closing the chat with its
visible control. Narrow mode can show the full chat, then return to the project
without losing the instruction draft. Failed, cancelled and completed work have
distinct text states; the existing approval card remains in the original chat.
Results: `test-results/project-agent/results.json`.

### Real provider evidence and remaining limits

A separate real DeepSeek Flash smoke made 5 actual provider HTTP attempts. The
primary naturally delegated exactly one bounded proof task through
`project_work`; the child inherited Full access, received an actual Allow once
reply, and wrote `project-proof.txt` inside its retained worktree. The shell
receipt completed with exit code 0 and the expected text was independently read
by the acceptance script. The primary summary cited the original child and
tool receipt while identifying unverified claims. The original tracked source
diff was empty. Results: `test-results/project-agent-real/results.json`.

The real-provider smoke has no GUI component; the Electron GUI evidence uses a
scripted model. Native GUI, signed packages and other platforms remain
unverified. This is local Project coordination, not shared Project sync or a
remote Task/Run dispatch integration. The first version requires the same Agent
when inheriting an advertised permission policy; incompatible cross-Agent
mapping fails explicitly. Worktrees start from committed HEAD, retain their
changes and are not merged automatically. Non-Git task directories start empty.
Interrupted work is not replayed automatically; original ACP load must be
supported for follow-up after restart. Summaries are explicitly requested, and
this proof task establishes no general research or scientific acceptance.

### Extraction and design review — 2026-11-14

The Project Agent changes were extracted from the shared checkout into the
`codex/project-agent` worktree for separate commits. Concurrent PR-viewer,
protocol and build-tool edits were excluded. The earlier checks and captures
above describe the original shared checkout; independent checks after
extraction passed the four contract cases, 26 ACP lifecycle cases, 58 Host
cases (one existing Docker case ignored), the approval transcript concept
case, repository checks and Native UI compilation. Ignored dependencies and generated font/Wasm
assets were reused locally; none are part of the extracted commits.

The user rejected the current UI. Working controls and readable screenshots
do not establish an acceptable information hierarchy: the status report
occupies the primary space and compresses the actual Agent conversation.
A read-only running Cursor review captured Library, List, Board, the primary
conversation and its compact Agent roster. The proposed conversation-centered
revision is recorded in the existing Project Agent execution plan. No redesign
or Cursor backend behavior is claimed by this review. Keyboard-only operation,
screen-reader behavior, dark mode and narrow-window behavior in Cursor were
not verified.

## Conversation-centered Project Agent — 2026-11-14

Source: `codex/project-agent` at `3df2db4d6` plus the UI revision in this
worktree. Build outputs and dependencies are isolated from the concurrent PR
checkout. No production deployment or installed-app replacement was performed.

The old report and separate instruction form have been replaced by the existing
central ChatPanel, compact primary/child navigation in the global sidebar, and
Project materials on the right. Real artifacts use the original conversation
catalog and Scientific Viewer. Research projects enter this view by default;
Overview remains available. Component/consumer migration is recorded in the
existing Project Agent task record. No theme or icon generation sources changed.

### Checks and observed behavior

- `npm run check` passed (1,250 bilingual messages and 86 shared icons).
- Nightly Rust tests passed: 49 Native-feature Chat cases and one real inline
  image integration case, including bound-session continuation/retarget
  admission; the ordinary suite passed 33 UI cases, 36 Chat core cases and 58
  Host cases with one existing prepared-Docker case ignored.
- Wasm, Host, Go Harness, Scientific Viewer, Web and Electron development builds
  passed. Native UI compilation passed separately.
- Actual isolated Electron L1 acceptance passed all 10 behaviors with 16
  scripted loopback model calls, actual Rust Host/Go Harness/MCP/shell effects
  and zero page errors. The primary stays selected during background child
  creation. Left navigation opens the original child in the central composer;
  real approval cards, append and stop controls use their existing owners.
- The summary was saved through the real message action as a versioned artifact
  with source message ID and SHA-256. Its actual Scientific Viewer preview was
  opened on the right, and switching Materials/Artifacts retained the central
  chat. The narrow resource header no longer overlaps; identity/version
  controls are beneath the titleband.
- Provider failure retained original errors; refresh failure retained the prior
  sessions and composer draft. Left navigation, theme changes and minimum
  window materials/back preserved the draft. Requested 920px width was clamped
  by Electron's existing 1000px window minimum; this is 1000px evidence.
- Restart restored Project membership, original history and the saved artifact.
  Direct input in the same composer loaded the original ACP session ID and
  appended exactly one user/assistant turn, without replaying old messages.
  An externally created session is marked Connecting before it is focused;
  successful creation no longer triggers a duplicate ordinary new-session call.

Electron receipts: `test-results/project-agent/results.json`. Inspected captures
include `01-ready-light.png`, `02-child-evidence.png`,
`06-saved-summary-artifact.png`, `08-narrow-dark.png`,
`08-narrow-materials-dark.png` and `09-restored-original-conversations.png`.
These show real development surfaces with explicitly scripted task text.

Actual macOS Native L1 checks separately observed central main/child Chat,
left navigation, right materials, light/dark hierarchy and a real shell follow-up
after restart with the same ACP identity and no duplicated history. Captures
and receipts are in `test-results/project-agent-redesign-native/`, including
`02-main-light.png`, `03-child-light.png`, `04-resumed-followup-light.png`,
`06-child-dark.png` and `native-followup-verification.json`.

### Limits

The final compact artifact header and Scientific Viewer preview were observed
in Electron. Native's isolated profile did not enable Viewer; its narrow-window
interaction was blocked by the macOS lock screen. Final Native compilation is
separate from these unverified interactions. No lock-screen bypass was attempted.
The new UI was not tested with a real model or in a signed release package;
these scripted flows do not establish scientific acceptance. Full keyboard-only
and screen-reader acceptance remain outside this run.

## PR #231 UI polish — 2026-11-14

The branch was synchronized with current master (including PR discussions)
before UI refinement. The central duplicate artifact header and redundant Main
Agent shortcut are removed. The right materials inspector has a wider reading
column and compact accessible link/refresh actions; the full resources page is
unchanged. Shared user turns have a neutral tonal surface rather than an input
outline, and selected sessions use the existing accent foreground/surface pair.

Repository checks, Wasm/Host/Web development builds, 49 Native-feature Chat
unit cases plus one image integration case, and Native UI compilation passed.
Actual Electron Project Agent acceptance passed all 10 flows with zero page
errors after the control/surface changes; final selection-color screenshots
were also captured in the same `test-results/project-agent/` directory. The
model remains scripted; actual shell, MCP, approvals, artifact preview and exact
ACP restart continuation are exercised. These changes have no additional Native
GUI acceptance beyond the earlier observed scope and final compilation.

GitHub PR: https://github.com/phodal/pero/pull/231. Captures are local ignored
artifacts; the connected GitHub API has no image-attachment upload operation.

PR #231's initial remote Bazel job exposed a stale rules_js input hash for the
added package.json test script. Regenerating with `bazel run @npm//:sync`
changed only that hash; `bazel test --config=ci //:checks` then passed all seven
checks. The existing lockfile incident record contains the recurrence. Remote
CI after the repair is not claimed complete by these local results.


## Default Agent with right Overview — 2026-11-14

Source: `codex/project-agent`, parent `1417f4faf`, with the entry/inspector
change in this revision. Actual macOS Electron acceptance passed all 11 flows
with zero renderer errors. In addition to the existing Host/Harness/MCP/shell
coverage, this run checked:

- Project entry shows the central Agent and right Overview directly.
- Goal editing is bounded inside the right inspector. Cancel retains the
  original central conversation and its unsent draft.
- The right Project views menu opens Tasks; selecting its Overview tab returns
  to the central Agent without clearing the draft.
- Restart restores the project Agent and right context without test-driven
  project navigation, then resumes the exact original ACP session.

`npm run check`, Wasm and Web development builds and Native UI compilation
passed. Final captures inspected include
`test-results/project-agent/01-overview-editor-right.png` and
`09-restored-original-conversations.png`; the final header uses the existing
bundled dots icon and a named Edit goal command. No new token or artwork was
added. The existing real artifact preview, failure recovery and dark/minimum
window flows also passed in the same run.

This is entry/interaction acceptance in Electron. The latest inspector changes
have no new Native GUI, signed-package or screen-reader acceptance. The model
is scripted; raw JSON visible in these fixture replies is explicitly scripted
assistant content, not evidence that a real model produces that layout. The
current broad user bubbles, prominent Projects selection and Composer density
remain visible differences from Cursor. Detailed observations and proposed
shared-component work are in the existing execution plan; matching Cursor's
visual quality is not claimed by a passing behavior suite.

## Cursor-style shared Chat and Project chrome — 2026-11-14

Source: `a216c597f` and its three preceding style commits, plus this verification
revision. User bubbles now fit content on the right, shared navigation selection
uses a neutral fill without an accent outline, Project headers occupy the
existing titleband and the Composer rests on one line with multiline expansion.

Verification completed:

- `npm run check`: TypeScript, theme/design/SDK generation, locales, contracts
  and shared icon checks pass. Catalog typecheck and all three design-token
  tests pass. Sources, not generated outputs, own the new radius/navigation role.
- Native-feature Chat: 49 cases pass. UI: 33 cases pass. Wasm/Web development
  builds and actual macOS Native binary build pass.
- Actual Electron Project Agent: all 12 flows pass, 16 scripted loopback model
  calls, actual Rust Host/Go Harness/MCP/shell and zero renderer errors. Added
  one-line → multiline → one-line checks without submitting the draft. Existing
  approval, cancellation, original ACP restart continuation, saved artifact
  preview, failure recovery and dark/minimum-window paths pass.
- Ordinary Electron Chat: stream, follow-up, stop, permission, long stream,
  reading-position retention, reload, history/draft retention, locale, dark and
  narrow flow pass with zero renderer/Host-event errors. Its fixed input click
  was replaced by the shared Composer's actual bounds after the layout change.
- Actual macOS Native development window: main/child selection, compact input,
  three-line draft expansion and clearing, and light/dark switching were
  observed using the real native controls. The isolated prior Native profile
  was copied for this visual check; no fresh Native tool execution is claimed.

Final inspected Electron captures are in `test-results/project-agent/`:
`01-overview-editor-right.png`, `01-multiline-composer.png`,
`09-restored-original-conversations.png`, `08-narrow-dark.png`,
`06-saved-summary-artifact.png` and `10-cursor-comparison-wide.png`.
The last uses 3840×2298 pixels / 1920×1149 logical pixels at 2× density, matching
the captured Cursor child-conversation reference. Actual Native captures are
`test-results/project-agent-cursor-native/02-multiline-dark.jpg` and
`03-child-light.jpg` (2880×1922 pixels / 1440×961 logical pixels at 2×).

`design-qa.md` records the paired-reference review, an initial double-fill
finding and its correction. No overlap of persistent controls was observed in
the inspected wide and minimum-window layouts. Native Viewer, Native minimum
window, full keyboard/screen-reader, real model and signed package acceptance
remain unverified in this iteration. Fixture markers and raw JSON belong to
scripted replies, not a claim about real-model output or scientific validation.

## Compact execution evidence and clean catalog — 2026-11-14

Source: `21f4bf2f2` plus this follow-up revision. The transcript retains readable
assistant prose and discloses exact same-turn tool receipt echoes through the
existing collapsed tool row. Unrelated or changed JSON remains visible. Original
messages and tool receipts remain in persisted history, and copy/save explicitly
operate on the original reply. Project catalog collection excludes implicit
delegated execution workspaces while preserving explicit saved projects.

Verification completed:

- Actual Electron Project Agent: all 14 flows pass, 16 scripted loopback model
  calls and zero renderer errors. New checks exercise initial collapse,
  expand/collapse, readable prose with the original receipt retained, catalog
  exclusion of all three child workspaces, and retained disclosure after restart.
  Existing approval, cancellation, artifact, failure recovery, dark/narrow and
  exact original ACP-session continuation flows pass.
- Native-feature Chat: all 50 cases pass, including exact receipt, streaming
  prefix, fenced receipt and unrelated/changed JSON cases. Repository checks,
  Wasm/Web builds and the actual Native development binary build pass.
- Ordinary Electron Chat passes streaming, follow-up, cancellation, permission,
  long stream, scroll retention, reload, history/draft retention, locale, dark
  and narrow flows with zero renderer or invalid Host-event errors.
- Actual macOS Native GUI inspection of the copied prior profile confirms both
  older child replies now retain their prose without the echoed JSON wall.
  Tool rows start collapsed; expanding shows the command, stdout and exit code.
  The catalog shows the one saved research project, with no child worktree rows.

Inspected Electron captures: `test-results/project-agent/02-child-evidence.png`,
`02-expanded-execution-evidence.png` and `06-clean-project-catalog.png`.
Native captures: `test-results/project-agent-cursor-native/04-evidence-collapsed.jpg`,
`05-evidence-expanded.jpg` and `06-clean-catalog.jpg`. Captures remain local,
ignored artifacts; no screenshot binaries are committed. Native inspection uses
persisted scripted execution history, not a new Native tool run. Real-model,
scientific acceptance, Native Viewer/minimum-window and signed-release scope
remain unverified.

## Merge review verification — 2026-11-14

The core CI failure at d0405f936 was reproduced locally: Host emitted the
undeclared permission_resolved kind. After editing host.tsp and regenerating,
Host protocol conformance passes with 44/121 declared event kinds observed.
Five Project domain cases, the runtime status projection table, 59 Host cases
(one existing prepared-Docker case ignored), 50 shared Chat cases and 81
Native-feature UI cases pass. The broker loopback test proves credentials
resolve the original primary despite a different supplied client thread, and
old credentials expire on rebind. Status cases cover mixed permissions/questions,
question resolution and successful follow-up clearing prior failure information.

Actual Host integration passes nine behaviors, including explicit rejection of
new Start input against an existing primary. Actual Electron passes all 15
Project flows with zero renderer errors; the added long-goal flow saves a valid
40-line goal, reaches Materials at minimum window height, then restores the
original goal and continues the original session checks. Inspected capture:
`test-results/project-agent/01-long-goal-materials-reachable.png`. Existing
receipt disclosure, original ACP restart, approval/cancel, failure, artifacts,
and narrow/dark flows remain passing. Repository checks and Wasm/Web builds pass.

These local results are distinct from remote CI on the pushed head. The known
standalone Virtual Cell release preparation failure is recorded in the existing
Desktop release issue and predates this PR on another branch. Signed package,
real-model/scientific and fresh Native GUI acceptance are not added by these
merge review repairs.


## Linked Data versions

The Data picker reads only the installed, enabled Data App's private version
catalog. It offers the latest version of each existing dataset; linking stores
the dataset ID and that version's asset ID, not a moving alias or a filesystem
path. A Project retains one linked version per dataset. A catalog refresh
does not change it; **Update linked revision** is explicit.

**Open** addresses the linked version in Data, even when a different version
is listed or the catalog is unavailable. Data checks the retained file when
opening, subject to its normal inspection bounds. Missing or changed bytes
do not fall back to the latest asset. The catalog's recorded SHA and observed
availability are not scientific verification.

## Fisher evidence to a pinned Notebook Finding (#79)

1. In Paper, open a completed Fisher Table III attempt and choose **Export
   Notebook evidence JSON**. Paper checks the frozen attempt, exact source scan
   and numerical recomputation. The receipt contains identifiers, digests and a
   bounded numerical result, not PDF bytes, observations, notes or a program.
2. In Notebook, insert an **Evidence** block, choose **Import Fisher evidence
   JSON**, review the preview and **Attach snapshot**. Write your own **Finding**
   and cite that Evidence block. Save the Notebook entry.
3. Link that saved Notebook revision to the Project. Opening the Project link
   keeps that revision read-only even after later saves. **Open Paper source**
   resolves the exact attempt and its Table III region in Paper, not the latest
   available attempt. Missing or changed evidence is reported rather than
   substituted. The checked receipt view performs no new scientific run.

The receipt digest detects changes to the captured values but is not a
signature. Notebook imports a recorded snapshot; Paper checks it against local
owner evidence again on reopen. The exact result, 19.1434 cm², is one numerical
reanalysis; the whole paper remains **NOT_ASSESSED**. The receipt alone is not
portable recomputation evidence: the standalone Fisher ZIP is the separate
explicit export. Neither route grants scientific acceptance or user authority.

On Phodal Studio (Mac), the opt-in Host contract used the original scan and
installed Notebook/Data Apps, computed a fresh Fisher attempt, linked the
Finding's saved revision to an actual local Project, and reopened that snapshot
after saving a newer revision without the receipt. That Fisher receipt path
was later removed from `tests/contracts/notebook-projects.mjs`. The remaining
Host contract still covers project listing, association, saved revisions and
owner navigation: `cargo build -p pero-host` and
`node tests/contracts/app-canvas.mjs`.
This is a local runtime contract plus component tests, not Native visual,
second-machine or second-researcher acceptance.

## Project workspace, first turn and recovery — 2026-11-23

The macOS ARM64 development checkout was at
`e03a3e631ffa7f7906d7e7ce6f6959d4b74a01cb` with the working Project navigation,
shared Composer, ACP prompt and startup recovery changes. The Wasm/Web and
Native development builds ran against the same Project Agent Host changes.

- `npm run test:project-agent` passed nine Host cases and 21 actual Electron
  flows, with 18 loopback model requests and zero renderer errors. The sidebar
  opened two signed-out Projects with independent drafts. All six right tabs
  retained the central session and draft. Tasks loaded the workspace ROADMAP.
- The first submit reached the bound primary once. The wire request contained
  the original message and frozen attachment, followed by explicitly delimited
  coordinator instructions and Project context. The original message history
  retained the submitted text. A rejected Host Start preserved the draft and
  its reference. A separate ACP initialize failure preserved one copy of the
  draft, showed Retry and reopened the same logical thread. The error cleared
  on readiness and one explicit send reached the model. Existing delegation,
  approval, cancellation, artifacts and restart flows also passed.
- The visible macOS Native development window at 1440 × 961 logical pixels
  showed the two projects, centered first Composer and independent right tabs.
  Switching Project restored the first draft and its selected Tasks tab.
  The first request delegated work to a child that wrote and returned shell
  evidence in its isolated worktree under Auto-review. The Host journal and
  the resulting file verified the parent/child relationship and the effect, and
  clicking the Project row returned to the coordinator. These captures precede
  the later title bar review.

Inspected Electron captures include
`test-results/project-agent/01-ready-light.png`,
`01-right-tasks-with-central-draft.png` and
`06-first-acp-start-failure-with-draft.png`. The Native captures and
`results.json` are in `test-results/project-agent-native-2026-11-23/`, including
`01-project-empty.jpg`, `03-tasks-retain-draft.jpg`, `04-child-evidence.jpg` and
`05-return-to-coordinator.jpg`. The ordinary Composer regression passed, and
the local Project start regression passed on the preceding Wasm build.
Both model runs used the scripted loopback provider. Real-model behavior,
signed packages, scientific acceptance and other Native platforms remain
unverified.

### Closable Project tab and right title bar

The final source through `0dd275f9d` passed 25 Electron flows with zero
renderer errors. Closing by mouse or keyboard and reopening from the sidebar
restored the same coordinator and its draft. The shortcut retained the hidden
Scientific Viewer pane and its view identity. The right-pane close and show actions retained the selected
view and central draft. At 1100 pixels, the Artifact controls occupied the
right title bar above the actual Viewer, and the central Project conversation
stayed visible. Materials remained reachable at Electron's 1000-pixel minimum.
An unsaved goal survived hiding the inspector, closing the Project tab and
visiting another Project. Cancel restored the original saved goal.

The matching Electron Research Projects suite passed all ten checks with
synthetic records in the actual Paper, Control Lab and Lab backends, including
editing, restart, exact linked-record navigation and unlinking.

The visible macOS Native development build repeated the Project tab close,
inspector hide/show and goal edit recovery at 1440 × 961 logical pixels.
A retained first draft delegated an observed shell run under the same Project.
Native accessibility exposed all six named overflow options, and Up then
Return chose Settings and displayed it as the active title-bar tab. This
verified the menu path's labels and keyboard controls.

Inspected Electron captures are in `test-results/project-agent/`, including
`01-project-inspector-reopened.png`, `01-restored-unsaved-goal.png` and
`06-midwidth-artifact-titlebar.png`. Native captures are in
`test-results/project-agent-native-titlebar/`, including `01-project-titlebar.jpg`,
`04-tab-reopened.jpg`, `06-goal-edit-restored.jpg`, `08-labeled-overflow.jpg` and
`09-keyboard-selected-settings.jpg`.

## Project Insights and pane resizing — 2026-11-24

Source `4c97026a7` with the Project Insights changes. Overview embeds the same
React/TypeScript App in both Workbench shells. The left navigation divider has
a wider drag target, and the project inspector reserves its left edge for the
existing splitter when the App is visible.

- Electron with the actual Rust Host and a scripted ACP Agent passed
  `node tests/e2e/project-insights.mjs`. Two Projects shared one checkout.
  The Beta request contained Beta's bound work only. Each Overview restored
  its own brief after switching and restarting. Discuss this brief prepared
  a draft with the original brief reference. Both splitters moved with
  pointer drags, and the left width was saved to Host preferences.
- In the macOS Native development window, two saved briefs loaded from one
  isolated journal. Switching Projects replaced the brief in the same
  WKWebView. Dragging the left navigation and project inspector splitters
  changed their reported widths from 260 to 330 and from 320 to 416 logical
  pixels. Both widths survived restart. The discussion action restored the
  Beta brief reference in a new draft without sending it.
- Inspected the empty light-theme Electron overview, the populated dark-theme
  Electron overview, and the Native overview with saved findings. The brief
  and goal shared the same surface and horizontal inset. The embedded brief
  placed actions on the heading row and removed the standalone pane split.
  The Electron captures are `beta-overview-empty.png` and
  `beta-overview-dark.png` in `test-results/project-insights/`. Generation used
  fixture data. The signed package and narrow Native layout were outside this run.

## Project deletion and first composer — 2026-11-24

Source: `190c7bdea` with the project deletion, sidebar divider and composer
changes in the macOS ARM64 checkout. Deletion removes a local project record
through Host workbench settings. The catalog remembers removed inferred sources.
Original files and linked records stay with their owners. The Sessions view
continues to open retained conversations.

`node tests/e2e/local-project-start.mjs` exercised both menu entries, cancellation,
deletion with available and unavailable directories, retained files and chat
history, and persistence after restarting Electron. It checked the empty
project composer against the conversation pane's bottom edge. The confirmation
and composer screenshots are in `test-results/local-project-start/`.

The development macOS Native app showed the empty composer at the bottom with
the directory unavailable. The overview menu opened the deletion confirmation,
and cancelling left the project visible. Electron performed the confirmed
deletion against temporary profiles. No installed release was replaced.

## Responsive project views — 2026-11-24

Source: `bdbe87724` with the project toolbar changes. The shared pane tab
component measures the localized label in the rendered font. The toolbar
reserves space for its controls and the selected tab, then exposes views in
project navigation order as width permits. The overflow menu lists hidden
views and the existing Delete project action.

Electron Project Insights verified three English tabs at 320 logical pixels,
Repositories & PRs at the intermediate width and all six at 640. Narrowing the
inspector moved the extra tabs back into the menu. The Project Agent suite
selected a hidden view by keyboard and checked that it became a tab. The local
project startup suite passed the existing deletion and cancellation flow.
The inspected wide capture is `test-results/project-insights/all-project-tabs.png`.

In the macOS Native development window, the Chinese inspector displayed
Overview, Materials, Tasks and Repositories & PRs at 320 logical pixels.
The menu displayed Execution environment, Settings and Delete project.
Selecting Execution environment with the keyboard brought it into the tab
row. Dragging the inspector to 640 displayed all six tabs and left Delete
project as the only menu action. The signed release was outside this run.

## Project inspector design components — 2026-11-30

Based on `2fa594462`. Overview, Materials, Tasks, Repositories & PRs,
Environment, and Settings share the existing project navigation and the
same section spacing, controls and quiet status text. The shared-only Code
deliveries and Campaigns use those components as well.

- Replaced pane-local padding, headings and empty paragraphs with
  `inspector_page`, `section_header`, and `section_message`. Tasks keeps
  its existing list scroll and pagination. Local ROADMAP, Cloud tasks, web
  sources and pull requests use shared list surfaces, with the existing
  filters and selection handlers.
- Project and delivery forms reuse the Settings panel, field, input and action
  layouts. Materials reuses the Settings confirmation frame and puts Chrome
  capture instructions under About. Project bindings, read/write ownership,
  and permission and review flows keep their existing entry points.

In the isolated macOS Native preview, opened all six views at a 320-point
inspector width. Checked goal and project-details editing and cancellation,
the materials picker, the Chrome capture help dialog, local ROADMAP, the
pull-request filter, and the signed-out Workers state. A read-only loopback
Cloud fixture opened Campaigns, Code deliveries (including opening and
cancelling its form) and Cloud Tasks. Environment showed the fixture worker
assigned to the selected project and omitted the other project's worker. The
final 640-point preview showed all six standard tabs together and loaded a
pull-request row from the local checkout's GitHub repository.

Native build and 92 UI unit tests passed, as did the Wasm UI check, repository
checks, and the Project Agent Host integration with its scripted loopback
model. Connected UI checks used fixture responses. Hosted review, delivery
submission and installed release behavior were outside this run.

## Project overview and materials list — 2026-12-03

Verified `3b1d002cf` with the overview, Insights and materials changes.
In the macOS Native development window with an isolated profile, inspected
the Chinese project inspector at 320 points in light mode and at 640 points
in dark mode. A saved fixture brief showed
the research goal, progress and items to verify in order, with source
actions. A second project showed the compact add-goal action and the empty
progress and verification states.

Combined the former App-reference and web-source sections into one shared
list surface. Reused the shared section and row components, and moved
unlinking to the existing dropdown menu component. The list opened with
two papers, one unrun experiment and one web excerpt. The paper,
experiment and web-excerpt filters each showed their own records. Opening
the excerpt showed its saved text, reason and research question. The
Add material picker exposed the Chrome capture help and the existing
App catalogs.

Native captures are in `test-results/project-layout-native/`. The Native
run used fixture research records and a saved brief. Its scope was the
local development preview.

Electron passed the research-project and project-insights flows. They cover
type filtering, opening the exact App records, unlinking, preference-save
recovery, and generation with the saved research goal in the scripted ACP
request. The Native UI suite passed 96 tests. The Insights app suite passed
six tests, and its TypeScript check and the repository checks passed.

The review reran both Electron flows after the fixes. A saved brief with
only a watch item now shows the progress empty state beside its verification
item. The Materials view shows loading only while a source request is
pending. If an available scope has yet to load, the view points to Refresh.
The shared-scope transition was reviewed in code. The Electron test used
local fixture sources.

## GitHub material intake and ontology Automation (2026-12-07)

The opt-in [live contract](../../tests/contracts/project-materials-live.mjs)
started an isolated Host profile and the Go ACP Harness using GLM-4.7. The
primary Agent discovered and called `project_materials` through `pero-project`.
Starting from the public PyBaMM repository root, Paper read the README at
`702f05d10476b0f00a626bc6e60046539dc7ed42`, the publisher HTML for
`10.5334/jors.309`, and the documentation. The repository material retained
both typed relations. The saved article excerpt is marked truncated.

Automation completed and the Research Ontology Host API returned two pending
assertions. Both came from the saved paper, with a matching material SHA-256
and byte range. The check compared each recovered range with the stored
quotation and reopened all three materials, the same Automation request and
the pending assertions after restarting the Host. It did not automatically
accept any assertion.

The machine's DNS returned reserved addresses for the publisher and docs.
The isolated test bootstrapped Paper with an explicit allowlisted live transport
to read those public sites. The shipping Paper transport's address policy was
unchanged. The browser check rendered the live-run assertion evidence from a
captured receipt in the Research Ontology App with light and dark themes, and
verified the review action stayed visible. The Native Workbench compiled. The
Native Materials inspector and signed packaging were not run for this slice.

## Project ontology (2026-12-03)

The PDF prototype's typed graph, schema and evidence inspector moved to
Project → Materials → Ontology. The view uses the same App SDK tabs, badges
and review controls. The Host stores assertions and review decisions by
Project ID. Paper provides exact quotations and opens the pinned PDF and
page. Existing prototype data stays under its original Paper profile path.

Verified `ad54bb17d` plus these changes on macOS arm64 with an isolated
Electron profile, the Rust Host and Paper's Python backend. The Project MCP
test used a scripted ACP adapter and an imported public PDF. It checked
exact quote recovery, replay, invalid types and digests, and denial when the
Paper belongs to a different project's materials. The desktop opened the
schema and graph from Materials, followed an evidence link to page 1,
recorded both review decisions, switched projects, and refreshed the saved
graph with Paper disabled. Inspected the light graph and schema and the
dark graph at the narrower window size.

A separate run used the MCP skill instructions and local `qwen2.5:3b`
through the QA ACP adapter. It generated a pending, typed evaluation
assertion from lines 10–11 of the abstract of DOI `10.1039/d5dd00275c`.
The result covers that model response, source location and typed storage.
Review of semantic support remains a user decision.

The structure navigator follows the class and relation views in
[Protégé](https://protegeproject.github.io/protege/views/class-hierarchy/) and
[VocBench](https://vocbench.uniroma2.it/doc/user/data_view.jsf). The graph
uses [Cytoscape.js](https://js.cytoscape.org/), the renderer used by the
cloned [PaperTrail](https://github.com/abs768/PaperTrail). The review layout
follows the list, canvas and inspector in the cloned
[Interactive Ontology Builder](https://github.com/sadmad/interactive-ontology-builder).

The updated Electron flow verifies class filtering, relationship constraints,
canvas zoom, drag and edge selection, search and review filters, source
navigation, persisted decisions, and isolation. The narrow dark check also
verifies that resize keeps the nodes within the canvas and that their labels
follow the current theme. The inspected screenshots and
`industry-desktop-receipt.json` are in
`/Volumes/P7/tmp/pero-project-ontology.gZSvB8`. Native passed a compile check.
The installed Native window and production Agent providers require separate
runtime verification.

The compact view moves the schema version to the tab tooltip and shows a
selected relation's constraint in its table row. Review states use icons
with accessible names, and the evidence link combines the title and page
range. The Electron rerun covers those controls, source navigation, decisions,
filters and the narrow dark layout. The same output directory contains the
compact screenshots and `compact-desktop-receipt.json`.

### Class graph and evidence groups

Schema opens on one relation type and offers the original table in the same
view. The class graph lays out source and target types and draws same-type
rules as loops. In the project graph, choosing a node reveals its incoming
and outgoing neighbors while keeping the camera in place. One directed edge
represents each typed triple. Its evidence picker preserves each assertion's
source, quote and review decision.

The two App tests cover directed and typed edge identity, evidence grouping
and same-type schema rules. An isolated macOS Electron run imported the public
PDF above and used the scripted ACP adapter to seed four assertions. It
verified three visible edges, node focus with a stable camera, independent
reviews of two PDF line ranges, review filtering, navigation to the pinned
PDF page, the class graph and table, and project isolation. Inspected light
and narrow dark screenshots. The screenshots and `graph-desktop-receipt.json`
are under `/Volumes/P7/tmp/pero-ontology-graph-qa.ch0ayC`.

### Object page and review log (2026-12-06)

The Research Ontology App opens an object page from a graph neighbor or a
linked Data dataset in Materials. The page shows identity and review status,
the owner's frozen Dataset version and digest, relations grouped by
predicate, evidence, referencing assertions and the review history. Review,
alignment and unlink each require a reason and append a record.

Contract tests cover same-name Datasets as separate objects, one exact name
rule for grouping and same-name candidates (case and spacing variants stay
separate names and two same-name objects stay separate), explicit
merge-or-create alignment, refusal to re-decide or to align an aligned end,
reverts and unlinks that keep history (a decision made while an assertion
was linked stays on the object page after the unlink, while another
object's links and an unapplied link stay off), and the same response for a missing
object and another Project's object. A repeated identical decision succeeds
and appends no record. A tampered log reports each record it cannot apply,
by position and reason, and later writes never add such a record. A runtime
test saves over a tampered file, keeps its invalid records and marks each
one in the object page history, and it refuses to rewrite a file that does
not parse. A Host test lists invalid records in the view response. A runtime
test loads a saved v1 file,
reviews and aligns it, and leaves another Project's file unchanged. Host tests
cover owner attributes for the frozen version only while the Project links the
owner, and refusal of a new object whose owner is not linked. App tests cover
graph node identity by object rather than by name, unaligned names keyed
exactly as the Host keys them, and a dataset location that shows its object
once a later snapshot aligns it while a page the person chose still wins.

Electron and Native desktop acceptance of the page has not been run. The
Data catalog does not expose a record count, so the page does not show one.
The Native shell was not compiled here: it needs the patched GPUI Kit.

### Project Agent text intake (2026-12-07)

An isolated macOS Native Preview used the real DeepSeek provider with a
Chinese sample brief containing 16 PR links. A bare paste returned a single
Chinese question and made zero tool calls. A request prefixed with
“整理资料” ran one `project_materials_save_note` call. Materials displayed
the resulting Notebook and opened revision 1. A previous confirmed intake
also reopened after restarting Native. SQL readback matched each saved
original against its exact submitted chat text.

The long brief retained its 16 underlined links at their positions in the
message. The inline PR preview continues to use the existing status and
navigation behavior for a standalone PR link. The inspection used the light
Native window. The integration contract separately exercised replaying the
same save request and retained one entry and one project reference.
