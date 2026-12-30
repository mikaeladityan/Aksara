-- Delete strategy: never delete (D11). Partition by month when the table grows past
-- tens of millions of rows.
CREATE TABLE audit_logs (
    id          UUID PRIMARY KEY,
    actor_id    UUID NOT NULL,
    action      TEXT NOT NULL,              -- "<module>.<verb>", for example "products.create"
    entity_id   UUID NOT NULL,
    payload     JSONB,                      -- changed fields; never secrets (S03)
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX audit_logs_entity_idx ON audit_logs (entity_id, created_at DESC);
CREATE INDEX audit_logs_actor_idx ON audit_logs (actor_id, created_at DESC);

-- Append-only (S17): the application role can add and read audit rows, never change them.
-- The role exists only on deployed databases. Local and #[sqlx::test] databases connect as
-- the owner, so the grant is skipped there.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        REVOKE UPDATE, DELETE, TRUNCATE ON audit_logs FROM aksara_app;
        GRANT INSERT, SELECT ON audit_logs TO aksara_app;
    ELSE
        -- Expected locally. On a deployed database it means S17 is not enforced: stop the deploy.
        RAISE WARNING 'role aksara_app not found: audit_logs is not append-only (S17)';
    END IF;
END
$$;
