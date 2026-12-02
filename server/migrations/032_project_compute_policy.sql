CREATE TABLE project_compute_policies (
    project_id text PRIMARY KEY,
    quota integer NOT NULL CHECK (quota >= 0),
    datasets jsonb NOT NULL
);

ALTER TABLE runs ADD COLUMN compute_admission jsonb;

CREATE INDEX runs_project_compute_active ON runs ((spec->>'project_id'))
    WHERE status IN ('running', 'cancel_requested')
        OR (status = 'reconcile' AND reconciliation IS NULL);
