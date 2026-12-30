-- Delete strategy: hard delete; sent rows are purged after 7 days by the outbox schedule.
CREATE TABLE outbox_jobs (
    id          UUID PRIMARY KEY,
    queue       TEXT NOT NULL,                 -- "<module>.<job>" (J07)
    payload     JSONB NOT NULL,                -- ids only (J04)
    run_after   TIMESTAMPTZ NOT NULL DEFAULT now(),
    attempts    INT NOT NULL DEFAULT 0,
    last_error  TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    sent_at     TIMESTAMPTZ
);
CREATE INDEX outbox_jobs_pending_idx ON outbox_jobs (run_after) WHERE sent_at IS NULL;
CREATE INDEX outbox_jobs_sent_idx ON outbox_jobs (sent_at) WHERE sent_at IS NOT NULL;

-- Runtime role grants (S17). UPDATE is per column: the columns the code writes. DELETE serves the
-- purge jobs (D11). No TRUNCATE.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        GRANT SELECT, INSERT, DELETE ON outbox_jobs TO aksara_app;
        GRANT UPDATE (run_after, sent_at, attempts, last_error) ON outbox_jobs TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: outbox_jobs has no runtime grants (S17)';
    END IF;
END
$$;
