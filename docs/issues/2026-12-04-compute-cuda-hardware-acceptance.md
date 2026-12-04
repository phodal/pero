---
kind: issue
status: closed
date: 2026-12-04
github_issue: 312
github_state: closed
github_url: https://github.com/phodal/pero/issues/312
related: https://github.com/phodal/pero/issues/249
---

# Compute acceptance — run a pinned workload on a physical CUDA GPU

## Disposition on 2026-12-04

Closed as not planned because a physical NVIDIA CUDA Worker is unavailable for live acceptance. The existing claim-matching and Apple Metal results remain in the [first-delivery verification](https://github.com/phodal/pero/blob/master/docs/fitness/compute-249.md).

## Goal

Verify the Compute path on one authorized Worker with a physical NVIDIA CUDA GPU. Claim matching already has PostgreSQL evidence and an Apple Metal workload has a published Run. CUDA execution needs its own hardware receipt and independent numerical check.

## Acceptance

- [ ] Admit a fixed workload through the existing Project, Worker and Compute path with a frozen input, dependency lock, CUDA requirement and minimum GPU memory. Record the observed device, memory, driver, runtime and Worker.
- [ ] Confirm that the matching Worker executes the workload on CUDA. Observe that CPU-only, wrong-backend and insufficient or unknown-memory candidates leave the CUDA-required Run unclaimed.
- [ ] Retain the exact Run, input and environment identities, GPU execution evidence, logs, output digests and one independently checked result within a predeclared tolerance. Recheck the exported evidence outside Pero.
- [ ] Record the tested device and software combination so the hardware acceptance can be repeated.

[Compute first delivery #249](https://github.com/phodal/pero/issues/249) · [Integrated Compute verification](https://github.com/phodal/pero/blob/master/docs/fitness/compute-249.md)
