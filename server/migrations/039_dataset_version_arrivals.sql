-- The dataset publisher names an exact predecessor; version labels are never sorted
-- or inferred. The existing trial remains the owner of the Run.
CREATE TABLE dataset_version_arrivals (
    project_id text NOT NULL,
    dataset_id text NOT NULL,
    version text NOT NULL,
    sha256 text NOT NULL,
    previous_version text,
    run_id text NOT NULL REFERENCES runs(id),
    published_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (project_id, dataset_id, version),
    FOREIGN KEY (project_id, dataset_id) REFERENCES dataset_analysis_bindings(project_id, dataset_id),
    FOREIGN KEY (project_id, dataset_id, previous_version)
        REFERENCES dataset_version_arrivals(project_id, dataset_id, version),
    CHECK (version IS DISTINCT FROM previous_version)
);
CREATE INDEX dataset_version_arrival_impacts ON dataset_version_arrivals
    (project_id, published_at DESC, dataset_id, version) WHERE previous_version IS NOT NULL;
