---
kind: analysis
status: active
date: 2026-11-29
github_issue: 249
github_state: open
github_url: https://github.com/phodal/pero/issues/249
---

# Compute epic #249 — reusable contracts and remaining gaps

Audit of `master` at `4254b0830`, plus the accelerator match and science-kernel idle expiry added on `cursor/compute-epic-249`. This is the P0 audit the epic requires before new abstractions. Candidate tools in the epic table (ASE, LAMMPS, OpenMM, GROMACS, ngspice-as-a-product, Optuna, BoTorch) are not mandatory integrations.

## Reuse these owners

| Contract | Owner | Do not replace it with |
| --- | --- | --- |
| Task, Run, attempt, lease, exact `RunRef` | Go control plane `server/internal/store`, `server/internal/runref` | a second queue |
| Finite campaign, review gate, retained evidence | `server/internal/campaign`, Temporal workflow in ADR 0037 | another workflow engine |
| Locked PyBaMM two-round acceptance | `scripts/science/pybamm-sweep/campaign_acceptance.py` | a new solver path |
| Worker admission | `server/internal/store/worker_admission.go` | a GPU-only scheduler |
| Software profile match | `crates/pero-runtime/src/environments` | a parallel environment model |
| Slurm submit, original job id, observe, cancel | `crates/pero-runtime/src/compute/slurm.rs` and Compute SSH/Slurm app | a second ReFrame runner or an MPI scheduler |
| Local CPU benchmarks and `bundle/verify.py` | `apps/hpc` | a universal evidence language |
| Control Lab frozen spec, candidate matrix, `search-next`, independent checks | `apps/control-lab/backend/control_lab` | a new optimizer |
| Persistent Python/R kernel and cell receipts | `harness/go/scienceenv` | a JupyterLab server |
| Virtual Cell baseline and two-machine PyBaMM | closed #58 and #59 | a reimplementation |

## Acceptance against the epic

| Epic item | State | Evidence |
| --- | --- | --- |
| First delivery: exact Run, Temporal campaign, review, PyBaMM replay | Done on master. #251–#254 are closed into #249. | ADR 0037, `server/internal/campaign`, `scripts/science/pybamm-sweep` |
| P0 audit | This record | — |
| P0 authorized locked Python/script, explicit inputs, output manifest | Partial. Quadrature, Control Lab, PyBaMM and HPC each freeze their own method. Compute still refuses arbitrary scripts. | `apps/compute/README.md`, `remote_method.rs` |
| P0 bounded batch on Task/Run | Partial. Campaign trials are ordered, at most 8, one in flight. Control Lab releases one frozen candidate at a time. There is no independent array with selective retry on the shared Run owner. | `campaign.go` `MaxTrials`, `store.py` `search-next` |
| P0 interactive kernel | Partial, now with idle expiry. Session identity, output limit, interrupt, restart and retained receipts already exist. Expiry closes the live process and keeps cells; it does not replay them. | `harness/go/scienceenv` |
| P0 Project Compute view | Partial. Shared Project campaign UI reads campaign evidence. It is not a worker, queue, log and artifact view for every compute Run. | `crates/pero-ui/src/research_projects/campaigns.rs` |
| P0 portable evidence package and independent check | Partial. HPC exports a ZIP whose `bundle/verify.py` uses the standard library. Campaign and Control Lab keep their own checkers. | `apps/hpc/README.md` |
| P1 GPU discovery and matching | Discovery and match exist. A failed probe is Unknown, an explicit empty device list is Absent, and short or unknown memory does not match. The local probe is not yet a dispatch gate on Worker admission, and no GPU method runs here. | `environments/accelerator.rs`, `compute/accelerator.rs` |
| P1 Slurm gateway with #60 | Partial. SSH/Slurm original-job observation and cancellation exist in fixture and loopback. #60 real-site OpenFOAM, MPI, `squeue`/`sacct` and accounting remain open. No second ReFrame was added. | `docs/issues/2026-11-02-hpc-benchmark-library.md`, `docs/fitness/remote-compute.md` |
| P1 large artifacts, selective staging, data-local execution | Partial. Remote attempts stage the frozen method and leave files over 1 MiB remote under `compute:<attempt>:<sha256>`. Project dataset versions are not a data-local policy. | `apps/compute/README.md` |
| P1 dependency orchestration | The concrete workflow is the Temporal campaign. A second engine is not justified. | ADR 0037 |
| P2 bounded optimization / active learning | Partial. Control Lab already freezes a parameter matrix, walks it with `search-next`, and aggregates checks without hiding failures. There is no result-conditioned proposal beyond that matrix, and the trials are not a parallel CPU pool. | `experiments.py`, `verification.py`, `store.py` |
| P2 event-driven analysis on a new dataset version | Open. Data can name a dataset version. No campaign starts from a new authorized version. | `apps/data/backend/semantic_domain.py` |
| P2 cross-lab admission, quotas, audit, data locality | Open. Project authorization and worker project scope exist. Quotas and cross-lab admission do not. | `worker_devices.go` |
| Showcase #58 Virtual Cell | Closed upstream. This audit does not reopen it. | GitHub #58 |
| Showcase #59 two-machine PyBaMM | Closed upstream. The campaign reuses that method. | GitHub #59 |
| Showcase Control Lab parameter optimization | Partial, as the P2 row. | `apps/control-lab` |
| Showcase #60 OpenFOAM / Slurm | Open. Local references are explicitly not site acceptance. | `apps/hpc/README.md` |
| Cross-cutting idempotency, cancellation, project isolation | Held for the existing Run and campaign paths. Not re-proved here for GPU or Slurm site jobs. | campaign and worker tests |

## Not claimed

No GPU job was executed. No Slurm site, MPI rank list or OpenFOAM pressure drop was observed. Idle expiry was not left running for 30 minutes; the journal and shell tests set the clock. `discover_local_accelerator` is the host probe and is not called from Worker claim.
