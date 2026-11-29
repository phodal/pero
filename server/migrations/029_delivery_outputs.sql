CREATE TABLE delivery_outputs (
    delivery_id text NOT NULL REFERENCES project_deliveries(id),
    kind text NOT NULL CHECK (kind IN ('proposal','candidate','approval','report')),
    run_id text NOT NULL REFERENCES runs(id),
    sha256 text NOT NULL CHECK (sha256 ~ '^[0-9a-f]{64}$'),
    content text NOT NULL CHECK (octet_length(content) BETWEEN 1 AND 65536),
    created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (delivery_id,kind)
);
