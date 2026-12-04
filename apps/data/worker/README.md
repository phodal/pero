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

## Acceptance

Run the PostgreSQL integration with a real Rust Worker executable and Python
3.12 on PATH. The test creates three small CSV versions on the temporary Worker
and starts the Worker against an isolated loopback control plane.

```sh
PERO_TEST_DATABASE_URL='<disposable PostgreSQL URL>' \
PERO_TEST_DATASET_WORKER='<absolute path to the built Worker>' \
go -C server test -race ./internal/httpapi -run '^TestDatasetArrivalStartsSharedAnalysis$' -count=1 -v
```
