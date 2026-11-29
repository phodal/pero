---
kind: analysis
status: active
date: 2026-11-29
github_issue: 249
github_state: open
github_url: https://github.com/phodal/pero/issues/249
---

# Compute epic #249 — reusable contracts and remaining gaps

Audit of `master` at `4254b0830`, plus the work on `cursor/compute-epic-249`. This is the P0 audit the epic requires before new abstractions. Candidate tools in the epic table (ASE, LAMMPS, OpenMM, GROMACS, ngspice-as-a-product, Optuna, BoTorch) are not mandatory integrations. Rows below match commands that were actually run in this workspace. GitHub issue #249 stays open.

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
| P0 authorized locked Python/script, explicit inputs, output manifest | Proven for one host-admitted script. `uv.lock` is required; requirements-only is refused. The invocation is `python -I -B script.py`. A missing declared output stays missing. The public remote request still admits only quadrature. | `cargo test -p pero-runtime --offline --lib locked_script` (2 passed, including a real `python3` `LocalOwner` run). `remote_requests_admit_only_the_fixed_method_and_typed_references` passed. |
| P0 bounded batch on Task/Run | Proven in process. The existing Temporal campaign workflow drives an input matrix: 1–32 inputs, 1–4 in flight, a full denominator, and selective retry of a failed attempt. The failed attempt stays beside the retry. Reconcile stays visible and in flight. Continue-as-New carries the original Run, and the restarted workflow observes that attempt instead of ensuring it again. The ordered campaign remains one in flight and at most 8 trials. The live Temporal gate is still open on this machine. | `go -C server test -race -count=1 ./internal/campaign/` passed. `go -C server test -race -count=1 ./internal/campaignruntime/` passed, including `TestMatrixRestartObservesTheOriginalAttempt`, `TestMatrixRetryKeepsTheFailedAttempt`, `TestReplayCampaignV1`, and `TestReplayCampaignV2`. `TestReviewedCampaignInventory` passed against an already-running local PostgreSQL. `TestResearchCampaignTemporal` was not started. `command -v temporal` found no CLI. Homebrew has no `temporal` formula. The SDK cache path `$TMPDIR/temporal-cli-v1.10.1` is absent, as are `/tmp/temporal-cli-v1.10.1`, `/opt/homebrew/opt/temporal/bin/temporal`, `~/.local/bin/temporal`, `~/bin/temporal`, and `~/.temporal/bin/temporal`. A search of `~/Library/Caches`, `~/go`, and `/opt/homebrew/Cellar` found no `temporal-cli-v1.10.1`. `/tmp/pero-temporal-deploy.ovxNbKpr/bin` contains `pero-server` and `pero-campaign` only. The test's `StartDevServer` downloads CLI v1.10.1 when `PERO_TEST_TEMPORAL_CLI` is empty, so that download was not started and the live test was not run. The in-process campaignruntime suite was not rerun. |
| P0 interactive kernel | Proven. Idle expiry remains. A journal now binds an environment identity and artifact notes. `Replay` keeps code, identity, and notes and has no kernel status. A Python receipt is not applied to the R or repl journal. | `go -C harness/go test -count=1 ./scienceenv/` passed. |
| P0 Project Compute view | Projection proven again. A missing result digest stays `campaign.missing`. The execution tab itself was not compiled and was not opened. `project_view.rs` is compiled for `wasm` or the `native` feature. On rustc 1.95.0, `cargo check -p pero-ui --features native --offline --ignore-rust-version --lib` stopped in the GPUI crates with `error[E0658]: use of unstable library feature result_option_map_or_default` at `gpui-pre-macos-0.3.11/src/window.rs:896`, `:957`, `:1068` and `gpui-fast-macos-0.1.13/src/window.rs:900`, `:961`, `:1073`. The wasm target `wasm32-unknown-unknown` is installed. `cargo check -p pero-ui --target wasm32-unknown-unknown --offline --ignore-rust-version --lib` exited 101 with `error[E0554]: #![feature] may not be used on the stable release channel` at `wasm_thread-0.3.3/src/lib.rs:1` (`feature(stdarch_wasm_atomic_wait)`). Neither check reached `project_view.rs`. `Cargo.lock` was restored. No browser session and no desktop session was opened. | `cargo test -p pero-ui --offline --ignore-rust-version --lib project_compute` passed (1). |
| P0 portable evidence package and independent check | Proven for a compute Run package. `verify.py` is standard library only. `python3 -I verify.py <dir>` passes a complete package, reports missing for an absent declared file, and fails a changed file. HPC `bundle/verify.py` is unchanged. | `python3 apps/compute/test/test_evidence.py` passed. |
| P1 GPU discovery and matching | Match rule and PostgreSQL claim query proven. An unknown probe claims the CPU run and leaves the GPU-required run queued. Short memory and the wrong backend claim nothing. A matching cuda observation claims that queued run. No GPU payload was executed. | `cargo test -p pero-runtime --offline --lib accelerator_match_keeps` passed. `PERO_TEST_DATABASE_URL` pointed at an already-running local PostgreSQL. `go -C server test -race -count=1 -v ./internal/store/ -run TestClaimKeepsCPUWhenTheAcceleratorIsUnknown` passed (0.07s). |
| P1 Slurm gateway with #60 | Software path proven. An empty controller identity is `unavailable` and job id 0 is not reported. Fixture submit, observe, cancel, and original-job reconciliation still pass. The Compute page typechecks, including the warning when a Slurm connection is not `ready`. The page was not opened. #60 real-site OpenFOAM, MPI, `squeue`, `sacct`, and pressure drop were not run and stay unchecked. | `cargo test -p pero-runtime --offline --lib an_unconfigured_site` passed. The full `cargo test -p pero-runtime --lib` run passed `slurm_over_ssh_preserves_queue_errors_original_identity_and_cancel_observation`. `node node_modules/typescript/bin/tsc -p apps/compute/tsconfig.json --noEmit` exited 0. |
| P1 large artifacts, selective staging, data-local execution | Proven. A file over 1 MiB is `compute:<attempt>:<sha256>` with empty bytes and is not written locally. A dataset reference is `dataset:<project>:<version>` and does not contain the location. No private bytes were uploaded. | `cargo test -p pero-runtime --offline --lib oversized_outputs` passed. `large_outputs_and_dataset_versions_stay_references` passed. |
| P1 dependency orchestration | Unchanged decision. The concrete workflow is the Temporal campaign. This change does not add Nextflow, Parsl, or a second engine. | ADR 0037. No new workflow package. |
| P2 bounded optimization / active learning | Proven for the existing frozen matrix. Search trials with more than one job use a pool of at most 4, the same store lock, and the same cancellation event. A failed constraint stays in the record. `search-next` after that failure stays on the one frozen candidate. Verification stays sequential. No new optimizer. | `python3 apps/control-lab/test/test_store.py` passed (9 tests, including the pool test). |
| P2 event-driven analysis on a new dataset version | Proven as one intent record. An authorized dataset version records one intent id. Repeating that version does not add another. A dataset with an empty project ref records nothing. The catalog file is unchanged. No workflow runtime starts. | `python3 apps/data/test/test_analysis_intent.py` passed. `python3 apps/data/test/test_workspace.py` passed (25). `python3 apps/data/test/test_analysis.py` passed. |
| P2 cross-lab admission, quotas, audit, data locality | PostgreSQL claim path proven for the same test as the accelerator row. A second shared run is refused at quota 1. A stored quota of 0 is not claimed. A client whose projects are `other` gets `ErrNotFound` from `ClientProjectRun` and `ClientRun`. | `TestClaimKeepsCPUWhenTheAcceleratorIsUnknown` passed against the already-running local PostgreSQL. `TestAcceleratorAndSharedAdmission` passed earlier in `go -C server test -race -count=1 ./internal/store/`. |
| Showcase #58 Virtual Cell | Closed upstream. This audit does not reopen it. | GitHub #58 |
| Showcase #59 two-machine PyBaMM | Closed upstream. The campaign reuses that method. | GitHub #59 |
| Showcase Control Lab parameter optimization | The parallel bounded search above. Not a new algorithm. | `apps/control-lab/test/test_store.py` |
| Showcase #60 OpenFOAM / Slurm | Software gateway plus explicit `unavailable`. Not site acceptance. | Slurm row above. Real-site boxes stay open. |
| Cross-cutting idempotency, cancellation, project isolation | Matrix restart observes the original attempt. Another project's client cannot read that run. The ordered campaign replay histories still replay. | campaignruntime tests and `TestClaimKeepsCPUWhenTheAcceleratorIsUnknown`. |

## Not claimed

No GPU job was executed. The PostgreSQL test only claimed a queued run whose spec asks for cuda. No Slurm site, MPI rank list, or OpenFOAM pressure drop was observed. Idle expiry was not left running for 30 minutes; the journal tests set the duration. The Project Compute execution tab was not opened. Native GPUI stops on rustc 1.95 with `result_option_map_or_default`, and the wasm check of the same view stops in `wasm_thread` 0.3.3 with `feature(stdarch_wasm_atomic_wait)`. The Compute remote page typechecked and was not opened. `TestResearchCampaignTemporal` was not run: the documented Temporal CLI 1.10.1 is not installed on this machine, and a new CLI distribution was not downloaded. The public remote request still admits only quadrature. An unconfigured Slurm gateway stays `unavailable`. GitHub issue #249 stays open.
