ALTER TABLE workers ADD COLUMN available_agents jsonb,
    ADD COLUMN agents_observed_at timestamptz;
