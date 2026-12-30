-- Revocable session; its id is the `sid` of the PASETO access token. Delete strategy: hard.
-- The `purge_expired_sessions` schedule deletes a row 30 days after `expires_at` or `revoked_at`
-- (D11). History stays in audit_logs. `expires_at` is a stored copy of `created_at` plus the
-- absolute limit, on purpose: a later change of the limit must not change live sessions.
-- See docs/modules/admin-auth/data.md.
CREATE TABLE admin_sessions (
    id            UUID PRIMARY KEY,
    account_id    UUID NOT NULL,
    ip            INET,
    user_agent    TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at    TIMESTAMPTZ NOT NULL,
    revoked_at    TIMESTAMPTZ,
    CONSTRAINT admin_sessions_account_fk FOREIGN KEY (account_id)
        REFERENCES admin_accounts (id) ON DELETE CASCADE,
    CONSTRAINT admin_sessions_user_agent_ck CHECK (char_length(user_agent) <= 500),
    CONSTRAINT admin_sessions_expires_ck CHECK (expires_at > created_at),
    CONSTRAINT admin_sessions_last_seen_ck CHECK (last_seen_at >= created_at),
    CONSTRAINT admin_sessions_revoked_ck CHECK (revoked_at IS NULL OR revoked_at >= created_at)
) WITH (fillfactor = 80, autovacuum_vacuum_scale_factor = 0.05);
-- List, oldest-first trim above 10, and the foreign key.
CREATE INDEX admin_sessions_account_idx ON admin_sessions (account_id, created_at);
-- The purge job reads both retention conditions.
CREATE INDEX admin_sessions_expires_idx ON admin_sessions (expires_at);
CREATE INDEX admin_sessions_revoked_idx ON admin_sessions (revoked_at) WHERE revoked_at IS NOT NULL;

-- Least privilege (S17 pattern): DELETE only here, for the purge job. No TRUNCATE.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        REVOKE ALL ON admin_sessions FROM aksara_app;
        GRANT SELECT, INSERT, UPDATE, DELETE ON admin_sessions TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: admin_sessions grants are not applied (S17)';
    END IF;
END
$$;
