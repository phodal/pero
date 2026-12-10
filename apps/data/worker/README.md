# Shared dataset analysis Worker

This Worker method counts data records after the header of a UTF-8 CSV version.
It accepts up to 10 MiB and keeps the source on the approved Worker. Its result
event reports the exact version, SHA-256, method and record count.

## Prepare the resident Worker

Configure an explicit Worker workspace and register the `pero-data-csv-records-v1`
Agent in its existing Agent configuration. Set `command` to a pinned Python 3.12
executable, `supervision` to `gate`, and `args` to the absolute path to
[`csv_records.py`](csv_records.py), followed by `--workspace` and that
workspace's absolute path. The method uses the standard library. Place the
approved CSV at `dataset-versions/<sha256>.csv` inside the workspace.

The operator adds the immutable version, its SHA-256, and the Worker and
workspace to the existing Project compute policy. Keep the other placements in
that policy. A Project Client then enables this one logical dataset under its
publisher credential. The binding retains that publisher, method, Worker and
workspace. The same publisher can disable future starts.

## Publish a version

```text
PUT /api/client/v1/projects/{project}/datasets/{dataset}/analysis
{"enabled":true,"method":"csv-records-v1","worker_id":"<worker>","workspace_key":"<workspace>"}

POST /api/client/v1/projects/{project}/datasets/{dataset}/version-arrivals
{"version":"<immutable-version>","sha256":"<64 lowercase hex characters>"}
```

Call the arrival endpoint from the authorized dataset publisher once the
registered bytes are resident. It returns the exact Run reference and the
frozen version, hash and method. Send the same publication again to recover
the original receipt. A changed hash for the same version conflicts. Review
the exact Run using the existing Project API and read its result in the Task's
retained execution events. A device-local Data import uses its own inspection
setting and remains local until the authorized publisher posts a version.

## Record and review a supersession

Use the same arrival endpoint and include the exact previous pin. The previous
version must already have an arrival receipt for the **same** dataset and
project (replay the old arrival first for older installs). The version labels
are not sorted or matched across datasets.

```json
{
  "version": "v2",
  "sha256": "<v2 SHA-256>",
  "supersedes": {"version": "v1", "sha256": "<v1 SHA-256>"}
}
```

An unknown predecessor or a digest mismatch returns 409 without creating a
Run or an impact notice; retry after publishing the correct predecessor. An
authorized duplicate retains the original Run and supersession. A shared
Project client reads `GET /api/client/v1/projects/{project}/dataset-impacts`, or
opens **Data version impact** in Project Overview, which refreshes while the
panel is visible. **Original Run** opens the persisted title, status and
summary for the exact prior attempt, even after the same Task is rerun. If
that attempt cannot be read, the panel reports it unavailable, never opening
a newer Run instead. A temporary refresh failure keeps visible results
marked as last known; access denial clears them. A notice marks the previous
attempt for review, without changing its
outcome or dispatching a rerun. The only new analysis is the existing, explicitly
enabled arrival method. The first view covers direct analysis Runs, not
Notebook findings, transitive paths or decisions. Disabling the binding pauses
future starts. Authorized Project members can still read existing impact
notices; the dispatch switch does not change read access.

## Pinned Notebook Finding and impact review

If the control plane has an existing shared Notebook binding for the Project,
open **Notebook Findings** on the version-impact row. It shows original saved
claims and revision numbers for Findings explicitly saved from that registered
analysis Run. Opening the panel never creates a Finding. **Add Finding from
this Run** requires an explicit claim and uses the existing Notebook owner's
revision check; it does not treat an execution success as scientific validation.

**Review Finding** records a human decision and reason scoped to the pinned
Finding revision and this old→new version pair. Later Notebook edits, replays
and another successor do not overwrite or inherit the earlier decision. These
actions never launch an analysis. No Notebook binding or unreadable evidence
is not a verified empty result. Overview refresh checks the open Notebook
binding again; a missing binding clears the old claim without hiding Run
history. Changing the public URL does not change research identity or rewrite
the original Notebook citation. This path does not scan arbitrary local entries,
import existing unrelated Findings, infer transitive effects, or expose a
separate shared Notebook editing surface.

The Project API accepts a `datasetRun` citation (dataset, version and exact Run
tuple) through the existing Notebook Findings save endpoint. The control plane
derives and checks the original Run and dataset digest before the Notebook owner
can save it. `POST /api/client/v1/projects/{project}/dataset-finding-impact`
lists one notice's pinned Findings using `dataset` and the successor `version`.
An optional review includes the expected entry, Finding ID/revision, request
ID, decision and reason. Authentication supplies the reviewer identity.

## Acceptance

Run the PostgreSQL integration with a real Rust Worker executable and Python
3.12 on PATH. The test creates small CSV versions on the temporary Worker
and starts the Worker against an isolated loopback control plane.

```sh
PERO_TEST_DATABASE_URL='<disposable PostgreSQL URL>' \
PERO_TEST_DATASET_WORKER='<absolute path to the built Worker>' \
go -C server test -race ./internal/httpapi -run '^TestDatasetArrivalStartsSharedAnalysis$' -count=1 -v
```

With the Electron Workbench built, set `PERO_TEST_DATASET_IMPACT_DESKTOP=1`
for the same test to open the shared Project as a reader before publishing
v2. The notice must appear without re-opening the view or clicking Refresh,
and Original Run must load the completed v1 attempt and both exact version
pins after a newer generation of the same Task has been dispatched. Set
`PERO_TEST_DATASET_NOTEBOOK=1` to start the real local Notebook owner with
temporary SQLite, save a Finding, replace the current revision, and check that
Desktop still opens and reviews the historical claim. The test
also checks that a 503 keeps the open Run marked stale, a subsequent successful
refresh clears that warning, and a 403 clears the previously visible content.
