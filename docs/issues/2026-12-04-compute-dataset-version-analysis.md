---
kind: issue
status: resolved
date: 2026-12-04
github_issue: 310
github_state: closed
github_url: https://github.com/phodal/pero/issues/310
related: https://github.com/phodal/pero/issues/249
pull_request: https://github.com/phodal/pero/pull/314
---

# Compute P2 — start shared analysis from an authorized dataset version

## Goal

Let a Project member opt in to run a pinned analysis when a newly authorized immutable dataset version becomes available. The Data App already supports device-local inspection on import and retains its receipt. This issue covers the shared Project Run and its evidence.

## Acceptance

- [x] Configure a Project binding for one dataset and one versioned analysis method. Use the authorized version and content digest as the Run input. Retain the dataset, method, exact Run and result references in the Project.
- [x] A newly eligible version starts one actual Worker execution. Duplicate delivery and restart recover the original Run. A subsequent eligible version receives its own Run.
- [x] Verify that a disabled binding, an unauthorized Project or dataset version, and an ineligible Worker cannot start the analysis. Respect the version's data-local policy.
- [x] Run a fixed public dataset through the shared Project path. Verify the result independently and retain the outcome for failed or unreconciled Runs.

## Local acceptance on 2026-12-04

Two fixed CSV versions ran on an actual macOS Rust Worker using Python 3.12,
the Go control-plane API and isolated PostgreSQL 17. The results retained the
version and input digest and matched the independent expected counts of 2 and
1. Reopening the control plane against the same database and redelivering
version 1 returned its original Run. Version 2 used its own Run. An approved
third version with corrupted resident bytes retained a failed Run and gave
back the same identity on repeat delivery.

The API refused a disabled binding, a different Project, a different
publisher from the same Project, an unregistered version, a mismatched hash
and the wrong Worker placement. Dataset bytes stayed in the Worker workspace.

[Worker configuration and reproducible acceptance](../../apps/data/worker/README.md)

[Compute first delivery #249](https://github.com/phodal/pero/issues/249) · [Integrated Compute verification](https://github.com/phodal/pero/blob/master/docs/fitness/compute-249.md)
