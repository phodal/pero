-- A browser pairing is a short-lived grant. The machine confirms it by enrolling
-- through the existing device identity; the code is not stored and is not a Worker token.
CREATE TABLE worker_pairings (
    id text PRIMARY KEY,
    digest bytea NOT NULL UNIQUE,
    owner_id text NOT NULL REFERENCES clients(id),
    projects text[] NOT NULL,
    expires_at timestamptz NOT NULL,
    confirmed boolean NOT NULL DEFAULT false,
    fingerprint bytea
);
