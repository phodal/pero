---
kind: issue
status: resolved
date: 2026-12-04
github_issue: 309
github_state: closed
github_url: https://github.com/phodal/pero/issues/309
related: https://github.com/phodal/pero/issues/249
pull_request: https://github.com/phodal/pero/pull/313
---

# Compute P2 — choose the next experiment from verified results

## Goal

Run a bounded adaptive campaign in a shared Project. A checked result from one trial determines the next experiment. The first Compute delivery verified fixed campaigns and Control Lab search over frozen candidates. Use the existing Campaign, exact Run and independent-checker paths.

## Acceptance

- [x] Run a pinned public CPU benchmark through an actual Worker. A declared policy uses verified metrics to select the next parameter set. Two controlled result variations lead to different next inputs.
- [x] Persist the prior Run and evidence digest, policy version, chosen inputs and reason. After a restart or repeated result delivery, recover the same decision and dispatch at most one Run for that decision.
- [x] Enforce the approved parameter bounds, trial budget, stopping criteria and any configured review gate. A failed check, missing evidence or unresolved Run remains visible and cannot drive the next experiment.
- [x] Export enough inputs, decisions and results for a second researcher to reproduce the choices and check the outputs.

## Local acceptance on 2026-12-04

Both adaptive campaigns ran against Temporal CLI 1.10.1, its Server 1.32.2,
isolated PostgreSQL 17, the Go control plane and orchestrator from this branch,
and an actual macOS Rust Worker running locked PyBaMM 25.10.2. The current
fixed two-round mode passed the same harness.

| Seed | Checked terminal voltage | Selected follow-up |
| --- | ---: | --- |
| `c05-t298` | 3.994882074759403 V | `c20-t308` |
| `c10-t298` | 3.82371717328527 V | `c05-t308` |

Each adaptive case recorded two actual solver starts and two independent
checks. Lost first and follow-up dispatch replies recovered the same exact
Runs. Restart restored the review gate and adaptive choice. Duplicate approval
returned one receipt. Unapproved inputs, a third dispatch, stale review and
cross-project review were refused. Queued cancellation stopped the original
Run and the expired lease held the campaign in reconciliation. Domain tests
also verified that missing or failed checks leave the follow-up skipped.

The exported plan, decision and raw outputs passed the independent checker.
The two adaptive histories and the fixed history replayed. The full Go
control-plane race suite passed with PostgreSQL. This acceptance used the
shared Project HTTP path and numerical reference checks on one host.

[Reproduction commands](../../scripts/science/pybamm-sweep/README.md)

[Compute first delivery #249](https://github.com/phodal/pero/issues/249) · [Integrated Compute verification](https://github.com/phodal/pero/blob/master/docs/fitness/compute-249.md)
