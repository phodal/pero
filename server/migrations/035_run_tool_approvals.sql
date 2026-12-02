-- One owner decision for the request bound to a Worker execution.
CREATE TABLE run_tool_approvals (
    run_id text NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    generation bigint NOT NULL,
    request_id text NOT NULL,
    descriptor jsonb NOT NULL,
    state text NOT NULL DEFAULT 'pending' CHECK (state IN ('pending','allowed','denied')),
    PRIMARY KEY (run_id,generation,request_id)
);
