-- Delete strategy: hard. The `retention.idempotency_keys` schedule deletes rows older than
-- 24 h (S11). The key scope is (actor_id, key). The Portal work adds the Tenant to the scope before
-- its first S11 endpoint.
CREATE TYPE idempotency_status AS ENUM ('in_progress', 'completed');

CREATE TABLE idempotency_keys (
    actor_id        UUID NOT NULL,
    key             UUID NOT NULL,
    request_hash    BYTEA NOT NULL,              -- SHA-256 of operation name + request body
    status          idempotency_status NOT NULL DEFAULT 'in_progress',
    response_status SMALLINT,
    response_body   JSONB,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (actor_id, key),
    CHECK (octet_length(request_hash) = 32),
    CHECK ((status = 'completed') = (response_status IS NOT NULL AND response_body IS NOT NULL))
);
CREATE INDEX idempotency_keys_created_at_idx ON idempotency_keys (created_at);

-- Runtime role grants (S17). UPDATE is per column: the columns the code writes. DELETE serves the
-- purge jobs (D11). No TRUNCATE.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        GRANT SELECT, INSERT, DELETE ON idempotency_keys TO aksara_app;
        GRANT UPDATE (status, response_status, response_body, updated_at) ON idempotency_keys TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: idempotency_keys has no runtime grants (S17)';
    END IF;
END
$$;
