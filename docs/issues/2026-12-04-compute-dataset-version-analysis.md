---
kind: issue
status: open
date: 2026-12-04
github_issue: 310
github_state: open
github_url: https://github.com/phodal/pero/issues/310
related: https://github.com/phodal/pero/issues/249
---

# Compute P2 — start shared analysis from an authorized dataset version

## Goal

Let a Project member opt in to run a pinned analysis when a newly authorized immutable dataset version becomes available. The Data App already supports device-local inspection on import and retains its receipt. This issue covers the shared Project Run and its evidence.

## Acceptance

- [ ] Configure a Project binding for one dataset and one versioned analysis method. Use the authorized version and content digest as the Run input. Retain the dataset, method, exact Run and result references in the Project.
- [ ] A newly eligible version starts one actual Worker execution. Duplicate delivery and restart recover the original Run. A subsequent eligible version receives its own Run.
- [ ] Verify that a disabled binding, an unauthorized Project or dataset version, and an ineligible Worker cannot start the analysis. Respect the version's data-local policy.
- [ ] Run a fixed public dataset through the shared Project path. Verify the result independently and retain the outcome for failed or unreconciled Runs.

[Compute first delivery #249](https://github.com/phodal/pero/issues/249) · [Integrated Compute verification](https://github.com/phodal/pero/blob/master/docs/fitness/compute-249.md)
