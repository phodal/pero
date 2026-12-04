CREATE TABLE dataset_analysis_bindings (
    project_id text NOT NULL,
    dataset_id text NOT NULL,
    publisher_id text NOT NULL REFERENCES clients(id),
    method text NOT NULL,
    worker_id text NOT NULL REFERENCES workers(id),
    workspace_key text NOT NULL,
    enabled boolean NOT NULL,
    PRIMARY KEY (project_id,dataset_id)
);
