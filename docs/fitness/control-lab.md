---
kind: verification_report
---

# Control Lab verification

At the time of the 2026-10-30 local checks below, no full Desktop, real-provider or
release-package acceptance was claimed. The implementation branch starts from
`bbf0e88f9df6ff891882d30473e1980f179827c7` (PR #62 merge).

## Local evidence (2026-10-30)

- Frontend strict TypeScript, five presentation tests, App write-schema validation and App bundle passed.
- The complete strict Python suite passed **21 tests, zero skips** on the locked
  environment: Python 3.12.14, control 0.10.2, NumPy 2.2.6, SciPy 1.15.3,
  Matplotlib 3.10.3 and actual ngspice 46. It includes P/PI analytic goldens,
  RC cross-engine checks, Sallen–Key AC/phase/transient oracles, child-process
  cancellation, authenticated transport, bounded proposals and saved evidence.
- Local ngspice was compiled into an isolated temporary prefix from the official
  `ngspice-46.tar.gz` source. SHA-256:
  `a0d1699af1940b06649276dcd6ff5a566c8c0cad01b2f7b5e99dedbb4d64c19b`.
  Configure options disabled X and readline; no system binary was installed.
- Real authenticated backend-process smoke passed all four templates: robust
  PID PASS (four final scenarios), P golden expected FAIL, PI golden PASS,
  and active filter PASS (three final scenarios). Wrong-token rejection,
  frozen-budget rejection, cancel, restart, rerun, export and missing-ngspice
  INCONCLUSIVE behavior passed. These are not Desktop screenshots.
- Independent review reproduced and fixed undersampled overshoot false PASS,
  near-resonance mistaken DC-gain false PASS, non-retryable failed attempts and
  stale previous final-batch evidence. Regression checks passed. Reports are
  deterministic across reopen/re-evaluation on saved observations.

## Goal binding development evidence (2026-10-31)

- On the working tree, strict Python science tests passed **22 tests with zero
  skips**, using real python-control and ngspice. This is scientific and
  backend evidence, not evidence of a model-run pass.
- App Use and SDK unit tests passed **21 tests**. They cover missing or changed
  references, foreign target IDs, cancellation, failed authentication,
  rejected and queued prompts, replay including truncated history and active
  restoration, generic App UI denial, and Computer Use authorization races.
  A separate loopback test passed through the actual Host `user_message`,
  scripted ACP and Desktop MCP with a simulated App backend; only the
  approved experiment was accepted. It does not open Electron or run a solver.
- Workbench and Product main-process bundles and TypeScript checks passed.
  [CI 41151222995](https://github.com/phodal/pero/actions/runs/41151222995)
  passed all 18 jobs for head `2a43437d36329b83fd53c782a857fffe91b5d35f`.
  Its Linux Desktop runs passed the Goal-bound scripted ACP fixture and the
  isolated fake-provider budget-exhaustion fixture; neither is a real model.
  A subsequent native macOS scripted ACP fixture also passed for this head.

## Real-provider development evidence (2026-10-31)

Two synthetic tasks ran through the real macOS Desktop, Host MCP and
`pero-agent-acp` against the configured official DeepSeek endpoint. Each ACP
process reserved at most three HTTP attempts, with `max-tokens=8192` and
`max-retries=0`. The shared ledger reserved **6/6** and the transport audit
recorded **6/6** attempts; no further requests are authorized in this budget.
The audit is written before transport and can conservatively overcount if a
process stops between recording and sending. Both runs exhausted their
three-attempt allocation; neither completed the Agent workflow.

- **P golden:** the Agent listed Skills, read the pinned `control-design`
  digest, attempted generic App Use, received `APP_GOAL_DENIED`, and then
  discovered the declared data tools. It made no experiment read or solver
  call before `BUDGET_EXHAUSTED`. This observed failure informed the revised
  test prompt and is seen development evidence, not a blind evaluation.
- **Active filter:** with that revised prompt, the Agent listed Skills, read
  the pinned `active-filter-design` digest, discovered the data tools and
  successfully read the approved experiment. It made no search or solver call
  before `BUDGET_EXHAUSTED`. This is also seen development evidence, not a
  blind evaluation.

Both experiments remained idle with zero candidates, trials, observations and
reports. The export validator checked the original Spec hashes but returned
`reportReproduced: false` for both because no report existed. Thus neither
case has a scientific PASS, FAIL or INCONCLUSIVE report; the Agent acceptance
is incomplete and does not establish a full backend report re-evaluation.
The retained local receipts and raw session/export artifacts are under
`test-results/control-lab-live/p-golden-wuKQCe/` and
`test-results/control-lab-live/active-filter-MzDYZl/` (ignored test artifacts).
All owned processes exited and both temporary profiles were removed.

The actual advertised tool set included `skill`, `chart_render`, MCP resource
listing/reading, and the Host `app_describe`, `app_use`, `app_write`,
`content_read` and `computer_use` tools. Computer Use was disabled in the
isolated profile and denied for the research session; neither model called
it. Native workspace/shell, coding and subagent tools were not enabled.

Provider-reported usage per attempt is shown as input / cache-read / output /
total tokens; these are reported values, not a dollar-cost estimate:

| Scene | Attempt 1 | Attempt 2 | Attempt 3 |
| --- | --- | --- | --- |
| P golden | 7,552 / 384 / 69 / 8,005 | 476 / 7,808 / 200 / 8,484 | 410 / 8,448 / 31 / 8,889 |
| Active filter | 1,931 / 6,144 / 55 / 8,130 | 541 / 8,064 / 90 / 8,695 | 491 / 8,576 / 111 / 9,178 |

## Earlier entry-point baseline (2026-10-30)

Before the Goal binding changes above, the Agent data route was narrowed to
reject experiment creation and changes to frozen criteria, modeling inputs
and candidate budget. Human creation remained on its existing route. At that
point the Host did not bind the experiment to a session, and generic App Use
could operate the human UI. The read-only Skills provided guidance rather than
enforcement. This is historical context, not a description of the current
working tree.

The narrowed Agent route and its negative cases passed the strict
science suite on Darwin 27: 21 tests, zero skips, with Python 3.12.11,
python-control 0.10.2 and ngspice 46. The locked SciPy 1.15.3 macOS 12 ARM
wheel was needed because the macOS 14 wheel failed to load on that host.
The frontend typecheck, six UI/schema tests and read-only Skill catalog tests
also passed. These results do not establish a real-model run.
The headed Desktop → scripted ACP → Host MCP → python-control fixture passed
at commit `2261733691751e0414fbd67cd7877d3360c7a3e3`, before the current Goal
binding, with `realModel: false`. Its persisted report was FAIL, four invalid
proposal or budget requests were rejected, and all owned processes exited
without recovery. This is not evidence that the present Goal binding passed
Desktop acceptance. The earlier local receipt was an ignored `test-results`
artifact and is not present in this checkout.

## Remaining gates

- Independent review found two resource/workflow defects after the CI and
  real-provider checks above: baseline evidence could not be inspected before
  spending the candidate budget, and adaptive ngspice output could exceed the
  observation point budget. Their fixes and the exact reproduction are tracked
  in [incremental baseline](../issues/2026-10-31-control-lab-incremental-baseline.md)
  and [adaptive sample budget](../issues/2026-10-31-control-lab-adaptive-sample-budget.md).
  These fixes and persistence-failure recovery were subsequently published at
  `21173170ba8510ccc3ce97c20a13c1a6de846e6a`; all 18 jobs in
  [CI 41156647170](https://github.com/phodal/pero/actions/runs/41156647170)
  passed. This receipt predates the workbench presentation update below.
- A complete real-provider Agent run still requires search, a locked candidate,
  full final scenarios and independent reproduction of the saved report. The
  six-attempt budget above is exhausted; do not automatically retry or raise it.
- Signed-product installation remains a separate acceptance level. Solver and
  fixture checks do not establish it.

See [design](../design-docs/control-lab.md) and
[App instructions](../../apps/control-lab/README.md).

## Workbench presentation update (2026-10-31)

The UI now prioritizes model setup, a single selectable response plot and
independent verification, with the candidate table below. History and raw
evidence use disclosures; failed metrics remain visible with their actual
values, limits and scenario counts. Numerical verdicts, frozen inputs and
execution permissions are unchanged.

Cloud checks passed strict TypeScript, eleven UI/schema tests and a standalone
frontend esbuild bundle. A real python-control record with twelve trials and
a FAIL final report was used for static rendering; this is not visual or
Desktop acceptance. The standard App build needs the external GPUI checkout.
Local cloud Chromium was denied a socket by the execution environment; no
sandbox protections were disabled and no user-desktop testing was performed.
The updated headed CI suite checks scenario and signal selection and captures
the real UI. Its exact-head result and screenshots must be checked before
claiming visual fidelity to the supplied references.

The `07bd485` hosted run produced real PID, filter, light/dark and narrow
screenshots; these were inspected against the supplied references. All four
solver cases, export reproduction and restart checks completed before a
missing-engine assertion ambiguously matched two valid errors. Three other
Desktop suites clicked the old New chat row after Insights moved above it.
[Test-target follow-up](../issues/2026-10-31-desktop-test-targets.md) records the
scoped assertions and shared pointer target. The suite remains unverified on
the follow-up commit until its own CI completes.

## Workbench copy review (2026-11-10)

The worktree based on `71e7c7d7` uses the existing App SDK controls.
Experiment history has its own action label. The draft groups Run and
Freeze beside the settings and keeps the budget limit beside its input.
Verification puts failed and inconclusive checks first, keeps scenario
coverage visible, and opens the full report in a dialog grouped by scenario.

TypeScript, 46 UI tests and the App build passed. On macOS, the built Web App
ran in the Codex browser against an isolated Control Lab backend using
python-control 0.10.2 and ngspice 47. At 1280 × 950, before and after captures
used the same default PID settings and the same saved record for result views.
The PID run rejected an invalid budget, evaluated five search scenarios,
locked a candidate and verified two final scenarios. The summary showed
8 of 9 checks passed, with settling at 6.05 s against a 5 s limit. Both
scenario groups exposed all 18 saved checks. Enter opened the report and
Escape returned focus to its trigger. The Sallen–Key draft showed the ideal
op-amp assumption and R/C units, then ran with ngspice. At 440 px the filter
result had no page-level horizontal overflow.

The Codex captures include the draft, search checks, final verification,
expanded report and filter draft. Electron, Native and the dark theme were
outside this browser check.

A second browser pass checked the actions by experiment stage. The PID
candidate could be locked with the permanent-lock hint visible, then verified
from the same candidate table. The locked view removed the proposal/search
toolbar. Re-evaluating the saved evidence kept the ledger at seven trials,
and verifying again added two trials. Both builds opened the same saved
report for the comparison screenshots. TypeScript, 46 UI tests and the App
build passed again.

## Bounded search decision record, 2026-12-02

The Control Lab backend ran on macOS arm64 with Python 3.12.11, python-control
0.10.2, NumPy 2.2.6, SciPy 1.18.1 and ngspice 47. All 59 backend tests passed
with `CONTROL_LAB_REQUIRE_SOLVERS=1`.

A loopback HTTP run froze three robust PID candidates and five search
scenarios per candidate. The baseline and two incremental steps produced 15
observations with exact attempt IDs and matching observation digests. A
fourth step was rejected without adding attempts. The passing candidates'
worst-case settling times were 6.05, 6.97 and 5.55 seconds. The third candidate
ranked first and passed the two final scenarios under the frozen criteria.
Independent re-evaluation of those saved observations reproduced the report,
and reopening the backend retained the decisions and best candidate. Fixture
checks retained failed and missing scenarios and the prior retry attempts.

The local acceptance receipt is
`/Volumes/P7/tmp/pero-249-scratch/control-lab-acceptance/receipt.json`.
