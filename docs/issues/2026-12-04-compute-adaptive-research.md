---
kind: issue
status: open
date: 2026-12-04
github_issue: 309
github_state: open
github_url: https://github.com/phodal/pero/issues/309
related: https://github.com/phodal/pero/issues/249
---

# Compute P2 — choose the next experiment from verified results

## Goal

Run a bounded adaptive campaign in a shared Project. A checked result from one trial determines the next experiment. The first Compute delivery verified fixed campaigns and Control Lab search over frozen candidates. Use the existing Campaign, exact Run and independent-checker paths.

## Acceptance

- [ ] Run a pinned public CPU benchmark through an actual Worker. A declared policy uses verified metrics to select the next parameter set. Two controlled result variations lead to different next inputs.
- [ ] Persist the prior Run and evidence digest, policy version, chosen inputs and reason. After a restart or repeated result delivery, recover the same decision and dispatch at most one Run for that decision.
- [ ] Enforce the approved parameter bounds, trial budget, stopping criteria and any configured review gate. A failed check, missing evidence or unresolved Run remains visible and cannot drive the next experiment.
- [ ] Export enough inputs, decisions and results for a second researcher to reproduce the choices and check the outputs.

[Compute first delivery #249](https://github.com/phodal/pero/issues/249) · [Integrated Compute verification](https://github.com/phodal/pero/blob/master/docs/fitness/compute-249.md)
