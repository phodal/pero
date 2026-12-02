CREATE TABLE run_metal_evidence (
  run_id text PRIMARY KEY REFERENCES runs (id),
  generation bigint NOT NULL CHECK (generation > 0),
  result bytea NOT NULL CHECK (octet_length(result) BETWEEN 1 AND 1024),
  result_sha256 text NOT NULL,
  checker bytea NOT NULL CHECK (octet_length(checker) BETWEEN 1 AND 4096),
  checker_sha256 text NOT NULL
);
