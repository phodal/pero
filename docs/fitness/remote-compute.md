---
kind: verification_report
---

# Remote Compute

## 2026-12-02 · OpenFOAM on Slurm

Compute's Remote execution tab prepares the fixed `openfoam-poiseuille-v1` case
on a saved Slurm connection. Host probes the controller and OpenFOAM v1912,
freezes the bundle and destination, and requires approval of the attempt digest.
Slurm allocates four MPI ranks with one CPU per rank, 1024 MiB and a five-minute
walltime. The allocation verifies the frozen entry point and files before
running the case. The execution receipt tracks the original cluster, marker,
numeric job ID, submission time, scheduler state and recorded exit.

**Observed environment.** macOS arm64 Host, authenticated OpenSSH to a disposable
Ubuntu 24.04 arm64 VM, actual Slurm 23.11.4 controller and compute node,
SlurmDBD/MariaDB accounting, OpenFOAM v1912 and Open MPI 4.1.6. The account
`science` used partition `validation` with one node and four CPUs. The VM and
build output were on P7.

- Job 7 entered `sbatch` once. The acceptance wrapper discarded its successful
  reply. After App/Host restart and real controller history purge, Host matched
  the original operation in `sacct`, recovered job 7, and reported `COMPLETED`,
  exit `0:0` and Use `Released`. A repeated approval was refused. Job 8 was
  independently held in the queue, requested for cancellation and observed as
  `CANCELLED` with the original job ID and Use `Released`. A separate adapter
  check waited for job 12's allocation-side readiness file before requesting
  cancellation. Slurm recorded that original running job as `CANCELLED` with
  its allocated node and end time. The checked-in wrapper repeated lost-reply
  recovery as job 13 and queued cancellation as job 15. The queued attempt
  recorded no allocated node.
- The authenticated App returned 12 frozen/collected artifacts. Every downloaded
  file matched its recorded SHA-256. Offline `python3 -I verify.py DIRECTORY`
  reported eight passing checks for job 7. Pressure drop was 0.3223648664 Pa
  against 0.32 Pa, for 0.7390% relative error and a 2% threshold. Mass imbalance
  was `1.16e-14` against a 0.1% threshold. The verifier found MPI ranks 0–3 on
  the recorded node.
- Chromium rendered the actual Compute App with the live private Host bridge.
  Preparation stayed disabled until the real probe returned OpenFOAM v1912.
  Probe, prepare, approval, observation, collection and downloaded
  `pressure.csv` SHA-256 were exercised against the same Slurm installation.
  Captures in `test-results/compute/` show the light preparation and collected
  states and the narrow dark collected state. The stacked attempt list sizes
  to its content within a scrollable bound so the selected evidence stays
  reachable at 440 px. Reopening three real attempts exposed a 34,386-byte
  App Use snapshot and exceeded its 32 KiB limit. The App now publishes
  bounded attempt summaries and renders full records and logs from the Host
  response. The Chromium regression exercises a log larger than 32 KiB.
  The latest browser run reopened that history, submitted job 17, downloaded
  `test-results/compute/slurm-live-evidence.zip` and passed both offline checkers.
  Archive integrity verified 12 files. The OpenFOAM checker matched job 17
  and reported four ranks, five pressure samples and the same metrics as job 7.
  ZIP SHA-256 `ea5859f32ef47624e7904ed37e1aa5d71a84080ce4666f9107426715bf4fed59`.
- Focused Rust Slurm fixtures also exercised rejected replay, absent queue and
  accounting, cancellation, and numeric job ID reuse with a different submit
  time. Compute TypeScript passed. The Python API suite passed 13 tests and the
  regular Chromium suite passed nine with the live scenario opt-in. The
  standard Compute build and staged App payload load also passed. The final
  Rust runtime library suite passed 194 tests with 12 opt-ins skipped.

The single-node laboratory setup exercised real allocation, MPI, accounting,
recovery and the physical check. External lab cluster access and its account
and partition policies remain unverified.
See [the benchmark record](../issues/2026-11-02-hpc-benchmark-library.md).

### Repeat the Slurm acceptance

Use a Host-authorized OpenSSH alias with strict host key checking, a shared
absolute attempt directory, and a site account authorized for four MPI ranks.
The login and allocated environment must expose OpenFOAM v1912, Python 3,
`srun`, `scontrol --json`, `squeue --json`, `sbatch`, `scancel`, `sacct` and
`sha256sum`. The acceptance requires a disposable site's accounting and
controller purge long enough to exercise the fallback within 180 seconds.

```sh
PERO_COMPUTE_SSH="$PWD/tests/environments/slurm-ssh-acceptance.py" \
PERO_TEST_SLURM_SSH_CONFIG=/absolute/ssh-config \
PERO_TEST_SLURM_HOST=site-alias \
PERO_TEST_SLURM_DIRECTORY=/absolute/shared-attempt-directory \
PERO_TEST_SLURM_ACCOUNT=science \
PERO_TEST_SLURM_PARTITION=validation \
PERO_TEST_SLURM_REPLIES=/absolute/scratch/sbatch-replies \
PERO_TEST_SLURM_DROP=/absolute/scratch/drop-reply \
PERO_TEST_SLURM_HOLD=/absolute/scratch/hold-job \
cargo test --locked -p pero-runtime --lib app_remote_slurm_reconciles_and_collects_openfoam \
  -- --ignored --nocapture
```

The test prints its evidence directory and writes completion, cancellation and
independent verification JSON there. The real-browser command below also accepts
a saved `slurm` connection in its cluster file.

## 2026-11-13 · SSH quadrature and initial Slurm owner

Source: independent checkout `pero-science-work/p1-remote-compute`, branch
`codex/science-p1-remote-compute`, based on `c4f4ecdaf85b0a23dc3b04e1581bd680bba67b23`
plus the changes recorded in this branch. No changes from the concurrent original
checkout or self-hosted machine/worker tasks were copied. Canonical implementation
tracking remains the [environment plan](../exec-plans/2026-11-02-ai4s-environments.md);
real Slurm/OpenFOAM gates remain in [#60's existing record](../issues/2026-11-02-hpc-benchmark-library.md).

## Delivered contract

Compute's standard App HTTP API forwards a typed private JSONL capability injected
by Rust `AppProcess`. Host owns the existing `EnvironmentUses`, remote process
identity, SlurmSite and execution receipts. The App can select saved non-secret
SSH/Slurm configuration and fixed quadrature inputs; it cannot supply commands,
keys, SSH flags, executables or an approval implementation. The capability and
system credentials are excluded from App resolve/iframe responses.

Preparation exclusively stages `entry.py`, `method.py`, `input.json`; input and
method hashes are checked before SSH dispatch and within the allocated Slurm
entry. Review freezes destination, observed submission software, method, input,
account/partition and fixed Slurm requests (1 CPU, 256 MiB, 600 s). A durable staged flag distinguishes complete preparation from interrupted/failed
staging; incomplete attempts cannot be approved. A submitted_at
intent and Use acquisition commit precede external dispatch. A lost reply blocks
another dispatch and preserves the original directory/job marker for reconciliation.

SSH execution is independent of the SSH connection and survives App/Host closure.
The owner persists PID/birth identity and stable actual owner start/end times;
confirmed process-group stop precedes Use release. Slurm still owns job/allocation
state. Unknown/empty state and missing history never imply queued or stopped;
queue read failures retain recorded evidence plus the error. Submission-side
software observations are explicitly separate from allocated node facts.

After confirmed stop, explicit collection snapshots bounded files and fixed
`compute:<attempt>:<sha256>` references. The authenticated `artifact` operation
resolves only saved digests, checks local snapshot integrity and returns original
bytes for download. Re-collection does not overwrite existing references. Partial
collection preserves available files, missing-file errors and the remote path;
retry only collects missing paths. This is per-attempt evidence in the existing
App data directory, not another generic artifact database or Run scheduler.

## UI migration

The existing draft dialog retains saved configuration/selection and adds the
shared Select for SSH versus Slurm. Existing Jobs becomes Owner receipts; it
keeps receipt/report readers and no longer implies a false site connection.
Remote execution composes public Field/Input/Select, Button, Feedback, Badge,
Split/ContentPane and MetadataList, preserving drafts and previous observations
on failure. It adds no page-local control skin. Preparation failure, unknown
submission, cancellation requested and owner-confirmed stop are separate states.

## Observed verification

PR #225 review correction: retained outputs and completed collection are separate
facts. The owner reports `collectionComplete` from its persisted output/error
receipt. Partial collection keeps already downloaded files and a retry action,
including after refreshing saved executions; retry does not submit another job.
The existing owner fact table and browser lifecycle exercise this recovery.

macOS arm64 development checkout, 2026-11-13 (L0 and scoped L2 local transport):

| Check | Observed result |
| --- | --- |
| Compute Python API tests | 12 passed under system Python 3.9.6; real loopback HTTP/private TCP fixture checks authentication, typed operations, invalid inputs and original artifact responses |
| Compute TypeScript | `npm --prefix apps/compute run typecheck` passed |
| Standard Compute build | `PERO_GPUI_KIT_PATH=/Users/phodal/test/gpui-kit node scripts/build/apps.mjs --app compute` passed; uses existing dependencies read-only via local ignored symlinks |
| Runtime library | `PERO_APP_PYTHON=/opt/homebrew/bin/python3.14 cargo test -p pero-runtime --lib -- --skip serve_remote_compute_for_browser_acceptance`: 171 passed, 9 opt-in ignored |
| SSH/Slurm transport fixture | 2 passed: immediate exit/gated dispatch, input hash mismatch, stable times, logs, original identity, replay refusal; Slurm account and original submit identity, failed/missing queue reads, cancellation and one updated receipt |
| Authenticated OpenSSH transport | 1 passed through disposable loopback sshd/key/known_hosts; actual remote Python 3.9.6, output SHA-256 and confirmed exit137 cancellation |
| Actual App → Host → SSH | 1 opt-in passed: fixed prepare has no Use/process, mismatched approval denied, run/logs/check result, collected bytes, repeated submit blocked, immutable download after remote mutation, Host restart, original cancellation, partial output recovery |
| Browser regression | 9 passed, 1 explicit real-Host test skipped in regular invocation; actual production UI/SDK/Python with fixture Host boundary |
| Browser + actual Host/SSH | 1 opt-in passed: clicked probe/prepare/approve/observe/collect; downloaded result.json and matched SHA-256; large-input execution then confirmed stop, exit137 and Use Released |

The runtime suite initially failed its unchanged `existing_scientific_environments`
probe with ambient Python 3.9; explicitly selecting installed Python 3.14 passed
that probe and the suite. No scientific runtime installation was performed.
Clippy `-D warnings` remains blocked by existing contracts/runtime diagnostics;
the new Slurm argument-count diagnostic was fixed using `SlurmInvocation`.
Incidental Cargo lock resolution was restored; no dependency change is intended.

Screenshots actually inspected:

- `test-results/compute/remote-prepared-light.png`: frozen preparation and approval.
- `test-results/compute/remote-collected-light.png`: fixed references/downloads.
- `test-results/compute/remote-unknown-narrow-dark-24px.png`: narrow, dark, 24px UI.
- `test-results/compute/remote-live-collected-light.png`: real SSH collected evidence.
- `test-results/compute/remote-live-stopped-light.png`: real SSH cancellation/exit137/Released.
- `test-results/compute/remote-preparation-failed-narrow-dark-24px.png`: staging failure, retained inputs and unavailable execution controls.

The browser's parent/iframe bridge is a development harness. No Native window,
Electron shell, signed distribution or production deployment acceptance is claimed.
Screenshots/test artifacts are local ignored evidence, not committed binary files.
The quadrature check records `scientificAcceptance: unreviewed`; it does not
establish scientific model validity, cross-platform equivalence or GPU performance.

## Reproduction and operations

Set up a pre-authorized SSH alias outside the App. Host uses `/usr/bin/ssh`,
BatchMode, strict known-host checking and existing config/agent. A workstation
must provide POSIX process groups, Python 3 and `ps`. No Windows SSH process-tree
control is claimed. `PERO_COMPUTE_SSH` is a trusted Host composition override
used by the isolated test wrapper; it is not an App setting.

With a disposable loopback sshd and trusted wrapper configured by the operator:

```sh
PERO_COMPUTE_SSH=/absolute/test-ssh-wrapper \
PERO_TEST_SSH=/absolute/test-ssh-wrapper \
PERO_TEST_SSH_HOST=loopback \
PERO_TEST_SSH_DIRECTORY=/absolute/shared-loopback-workdir \
cargo test -p pero-runtime app_remote_loopback_run_collect_restart_and_cancel -- --ignored --nocapture
```

The test expects a loopback filesystem shared with Host so it can deliberately
mutate original files and prove snapshot immutability. It is not a remote-site
acceptance command. The separate `ssh_live_method_logs_collection_and_cancellation`
opt-in tests the transport against an explicitly selected SSH endpoint.

Browser real-Host test: start the ignored
`serve_remote_compute_for_browser_acceptance` with trusted Host SSH configuration;
it creates a short-lived private `test-results/compute/ui-host-access.json`.
Provide a non-secret connection file at `ui-loopback-cluster.json`, then run:

```sh
PERO_COMPUTE_BROWSER_ACCESS=test-results/compute/ui-host-access.json \
PERO_COMPUTE_BROWSER_CLUSTER=test-results/compute/ui-loopback-cluster.json \
node --test --test-name-pattern='opt-in real Host' apps/compute/test/workspace-browser.mjs
```

Touch `test-results/compute/ui-host-stop` to end the bounded acceptance capability.
Its private access file is removed on exit. Disposable sshd, test credentials and
remote test directories are removed after acceptance; no system SSH configuration
or user key store is changed.

The November 13 Slurm site acceptance plan required:

1. An authorized login alias/known-host entry; Python3 on login and allocated nodes;
   `scontrol --json`, `sbatch`, `scancel`, `sha256sum` in noninteractive PATH.
2. Writable shared absolute work directory, authorized account/partition and site
   approval for the fixed CPU/memory/walltime requests. Probe actual cluster ID.
3. A queued submission, actual allocation and recorded `allocation.txt`, original
   payload/input hashes, stdout/stderr, completed output download/hash, cancellation
   during queue and running phases, and accurate denied/unavailable responses.
4. Restart/reconnect and lost-receipt handling against original marker/job/time,
   including site accounting after controller history purge.
5. Site-specific software/environment, MPI/OpenFOAM and scientific validation from
   their domain owners.

That November 13 run covered local transport. The December 2 entry above records
the later real Slurm and OpenFOAM checks.
