-- Internal Admin login identity and auth state. Delete strategy: never in the admin-auth module
-- (D11); a suspended Account is the lifecycle. The password hash is Argon2id (PHC string); no
-- token and no raw password is stored. See docs/modules/admin-auth/data.md.
CREATE TYPE admin_account_status AS ENUM ('active', 'suspended');

CREATE TABLE admin_accounts (
    id                   UUID PRIMARY KEY,
    role_id              UUID NOT NULL,
    email                TEXT NOT NULL,       -- stored in lower case
    name                 TEXT NOT NULL,
    password_hash        TEXT NOT NULL,
    status               admin_account_status NOT NULL DEFAULT 'active',
    password_reset_required BOOLEAN NOT NULL DEFAULT false,
    failed_login_count   SMALLINT NOT NULL DEFAULT 0,
    locked_until         TIMESTAMPTZ,
    password_changed_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_login_at        TIMESTAMPTZ,
    version              INT NOT NULL DEFAULT 1, -- optimistic lock of an Account (admin-accounts BR24, D12)
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT admin_accounts_role_fk FOREIGN KEY (role_id)
        REFERENCES admin_roles (id) ON DELETE RESTRICT,
    CONSTRAINT admin_accounts_email_uq UNIQUE (email),
    CONSTRAINT admin_accounts_email_ck CHECK (email = lower(email) AND char_length(email) BETWEEN 3 AND 254),
    CONSTRAINT admin_accounts_name_ck CHECK (name = btrim(name) AND char_length(name) BETWEEN 1 AND 120),
    CONSTRAINT admin_accounts_password_hash_ck CHECK (password_hash LIKE '$argon2id$%'),
    CONSTRAINT admin_accounts_failed_login_count_ck CHECK (failed_login_count >= 0),
    CONSTRAINT admin_accounts_version_ck CHECK (version >= 1)
) WITH (fillfactor = 90);  -- room for HOT updates of the lockout and login-time columns
CREATE INDEX admin_accounts_role_idx ON admin_accounts (role_id);

-- The BR6 count and the account list filter (D02).
CREATE INDEX admin_accounts_status_role_idx ON admin_accounts (status, role_id);

-- BR6 guard (D13): at commit, at least one active Account with a settled password must hold a Role of a
-- system Position. The advisory lock key is the same literal as
-- `ADMIN_SUPER_ADMIN_LOCK_KEY` in the repository. The lock is re-entrant in one transaction, so a
-- service transaction that already holds it does not wait. A parallel transaction waits here until
-- the first commits, then counts the committed state.
CREATE FUNCTION admin_super_admin_guard() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(7243051900001);
    IF NOT EXISTS (
        SELECT 1 FROM admin_accounts a
          JOIN admin_roles r ON r.id = a.role_id
          JOIN admin_positions p ON p.id = r.position_id
         WHERE a.status = 'active' AND NOT a.password_reset_required AND p.is_system
    ) THEN
        RAISE EXCEPTION USING ERRCODE = 'check_violation', MESSAGE = 'last_super_admin';
    END IF;
    RETURN NULL;
END
$$;

CREATE CONSTRAINT TRIGGER admin_accounts_super_admin_guard
    AFTER UPDATE OF status, role_id, password_reset_required OR DELETE ON admin_accounts
    DEFERRABLE INITIALLY DEFERRED
    FOR EACH ROW EXECUTE FUNCTION admin_super_admin_guard();

-- Least privilege (S17 pattern): no DELETE, no TRUNCATE for the runtime role.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        REVOKE ALL ON admin_accounts FROM aksara_app;
        GRANT SELECT, INSERT ON admin_accounts TO aksara_app;
        -- UPDATE only on the columns that the code writes. A new column needs its own GRANT.
        GRANT UPDATE (role_id, email, name, password_hash, status, password_reset_required, failed_login_count,
                      locked_until, password_changed_at, last_login_at, version, updated_at)
            ON admin_accounts TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: admin_accounts grants are not applied (S17)';
    END IF;
END
$$;
