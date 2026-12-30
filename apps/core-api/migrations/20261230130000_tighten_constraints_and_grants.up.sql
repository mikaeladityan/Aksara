-- Repairs the tables of 2026-12-30 (docs/plans/2026-12-30-standards-hardening.md, F2 to F4). No new table.
-- CASCADE admin_sessions: a session cannot outlive its Account; audit_logs keeps the history.
SET LOCAL lock_timeout = '5s';

-- Every client or code text has a length limit (schema-design.md §2).
ALTER TABLE audit_logs ADD CONSTRAINT audit_logs_action_ck
    CHECK (action ~ '^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$' AND char_length(action) <= 100);
ALTER TABLE outbox_jobs ADD CONSTRAINT outbox_jobs_queue_ck CHECK (char_length(queue) BETWEEN 1 AND 100);
ALTER TABLE outbox_jobs ADD CONSTRAINT outbox_jobs_last_error_ck CHECK (char_length(last_error) <= 2000);

-- Every constraint has a name of ours (D13).
ALTER TABLE idempotency_keys RENAME CONSTRAINT idempotency_keys_request_hash_check TO idempotency_keys_request_hash_ck;
ALTER TABLE idempotency_keys RENAME CONSTRAINT idempotency_keys_check TO idempotency_keys_response_ck;

-- UPDATE only on the columns that the code writes (S17). A new column needs its own GRANT.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        REVOKE UPDATE ON admin_sessions FROM aksara_app;
        GRANT UPDATE (last_seen_at, revoked_at) ON admin_sessions TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: the column grants are not applied (S17)';
    END IF;
END
$$;
