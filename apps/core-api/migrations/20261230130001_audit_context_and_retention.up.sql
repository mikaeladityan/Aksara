-- Audit context and a two-year retention (owner, 2026-12-30). Delete strategy of audit_logs from now on: hard, by
-- purge_audit_logs() only. The table will grow by time: `created_at` is its future partition key.
-- audit_logs mixes rows of the platform (tenant_id NULL) and of Tenants, so it has no row level security. A Tenant
-- reads its history through a service that filters by tenant_id.
SET LOCAL lock_timeout = '5s';

CREATE TYPE audit_actor_type AS ENUM ('user', 'system');

ALTER TABLE audit_logs
    ADD COLUMN actor_type audit_actor_type,
    ADD COLUMN tenant_id  UUID,
    ADD COLUMN request_id TEXT,
    ADD CONSTRAINT audit_logs_request_id_ck CHECK (request_id ~ '^[A-Za-z0-9-]{8,64}$');

CREATE INDEX audit_logs_created_idx ON audit_logs (created_at);
CREATE INDEX audit_logs_tenant_idx ON audit_logs (tenant_id, created_at DESC) WHERE tenant_id IS NOT NULL;

-- The runtime role cannot DELETE (S17). This function runs as the table owner and holds the limit itself, so the
-- role can remove old rows and never a recent one. It returns the number of deleted rows.
CREATE FUNCTION purge_audit_logs(batch INT) RETURNS BIGINT
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, pg_temp AS $$
    WITH gone AS (
        DELETE FROM public.audit_logs
         WHERE id IN (SELECT id FROM public.audit_logs
                       WHERE created_at < now() - interval '2 years'
                       ORDER BY created_at LIMIT greatest(least(batch, 5000), 0))
        RETURNING 1
    )
    SELECT count(*) FROM gone
$$;
REVOKE EXECUTE ON FUNCTION purge_audit_logs(INT) FROM PUBLIC;

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        GRANT EXECUTE ON FUNCTION purge_audit_logs(INT) TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: the audit retention cannot run (S17)';
    END IF;
END
$$;
