-- An explicit conversation is owned by the client who paired the selected Worker.
-- Regular Runs have no live-session mailbox.
ALTER TABLE runs ADD COLUMN conversation jsonb;
