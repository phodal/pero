# Compute

Compute saves non-secret SSH workstation / Slurm connection configurations and
consumes the Rust Host's remote execution capability. Authentication uses the
Host's OpenSSH configuration, agent and existing `known_hosts`. The App never
receives passwords, key material, SSH options or command/executable selection.

In **Remote execution**, choose a saved connection and probe access. On SSH,
prepare the bundled CPU midpoint quadrature method with samples and repetitions.
It requires Python 3.9 or later and uses the standard library. The Host stages
the script, `pyproject.toml`, `uv.lock` and the selected `input.json`. The
method bounds its walltime to 600 seconds.

On Slurm, prepare the fixed OpenFOAM v1912 pipe-flow benchmark. Review its
account, partition and allocation request of four MPI ranks, one CPU per rank,
1024 MiB and 300 seconds. Preparation requires a successful site probe for the
selected environment.

Preparation creates an exclusive remote attempt directory and freezes the
method, inputs, destination and observed submission software into a digest.
**Approve and submit** starts the reviewed computation.

Host commits the existing `EnvironmentUses` transition and submission intent
before dispatching. SSH records an original remote process group independently
of the SSH connection. Slurm uses the existing `SlurmSite`, original job marker,
cluster, job ID and submit time; queued is distinct from allocation. The allocated
wrapper verifies the frozen entry, method and inputs before scientific work.
Unknown submissions are never replayed. Observe the original identity instead;
lost Slurm receipts/controller history require operator reconciliation at the
retained site/path, rather than an invented empty queue or stopped result.

Observe reads original status and bounded logs. Cancellation requested and owner
confirmed stop are distinct. Closing the App/Host leaves submitted remote work
running; reopen and observe/cancel the original attempt. A Use releases only
after durable original stop evidence. Host snapshots collected files by SHA-256;
`compute:<attempt>:<sha256>` resolves through the authenticated artifact operation.
Downloads return those local immutable bytes even if remote files change.
Repeated collection retains existing references. Missing files are reported as
partial collection, keeping the remote directory and allowing an explicit retry
of missing files only. Files are bounded to 1 MiB each, 4 MiB per transport read.
A file over 1 MiB stays at `compute:<attempt>:<sha256>`. The transport stages
only selected inputs up to 1 MiB after matching their digests. Data-resident
inputs stay at their owner. The dataset reference
`dataset:<project>:<version>` carries the version identity. Shared Task
placement uses the Project compute policy. [Project compute policy](../../server/README.md#shared-compute-quota-and-resident-datasets)

The SSH process checks the frozen digests before launching
`python -I -B script.py`. Collection keeps missing outputs and changed frozen
inputs visible as partial evidence. The result records the numerical check and
`scientificAcceptance: unreviewed`. Rerun the collected quadrature inputs in a
local directory with `uv run --locked --offline python -I -B script.py`.

The Slurm benchmark records allocation, logs and raw evidence separately from
the independent physical checks. Run `python3 -I verify.py DIRECTORY` with the
collected verifier and evidence files. If the controller or required OpenFOAM
environment is unavailable, the gateway shows the failed probe before submission.

**Download evidence ZIP** packages the selected attempt's collected evidence
and lists missing files and retained references in its manifest. Extract the
archive and run `python3 -I verify.py .` for file verification. The OpenFOAM
archive also includes `check-openfoam.py` for the physical and numerical checks.
The manifest keeps the original digest for files whose exported copy hides the
attempt directory. **Download original** still gives the collected source bytes.

**Owner receipts** reads the existing `executions/` directory. Submission and
later scheduler observation replace the same owner receipt, rather than creating
another Run database. It is not a site-wide queue listing. **Experiment reports**
retains the existing six-experiment PyBaMM snapshot import and downloads; these
collector observations are separate from the remote method.

The standard Python backend stores configuration in `clusters.json`; the Host
stores private remote invocation/evidence files under `.remote/` in Compute's
App data. The private JSONL capability is injected only into this App backend.
There is no public arbitrary-command API, approval queue, retry scheduler or
generic artifact database. A compute Run that is not already covered by the HPC
or campaign checkers can be packed with `apps/compute/evidence` and rechecked by
`python3 -I verify.py <package>`; a missing file stays missing. GET/POST
`/api/remote` forwards typed operations; original
configuration/report APIs remain compatible with legacy Slurm drafts.

Validation:

```sh
npm --prefix apps/compute run typecheck
npm --prefix apps/compute test
npm --prefix apps/compute run test:browser
node scripts/build/apps.mjs --app compute
PERO_APP_PYTHON=/path/to/python3.12 cargo test -p pero-runtime --lib
```

Authenticated loopback commands, screenshots and real Slurm site prerequisites:
[remote Compute verification](../../docs/fitness/remote-compute.md).
