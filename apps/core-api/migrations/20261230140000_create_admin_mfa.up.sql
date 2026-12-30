-- Second factor of an Internal Admin (docs/modules/admin-auth/data.md, ADR 0014). Delete strategy:
-- hard (D11). An MFA reset deletes the rows of both tables; a renewal replaces the recovery codes. History
-- stays in audit_logs.
-- CASCADE admin_mfa_credentials: a second factor has no meaning without its Account.
-- CASCADE admin_mfa_recovery_codes: a recovery code replaces a credential; without one it opens nothing.
--
-- Lock order: the `admin_accounts` row, then these rows, then `admin_sessions`.
CREATE TABLE admin_mfa_credentials (
    account_id        UUID PRIMARY KEY,
    secret_encrypted  TEXT NOT NULL,           -- PASETO v4.local, bound to account_id
    key_id            TEXT NOT NULL,           -- which MFA key encrypted the secret (BR33)
    confirmed_at      TIMESTAMPTZ,             -- NULL while the enrollment waits for its first code
    last_used_step    BIGINT NOT NULL DEFAULT 0, -- the 30 s step of the last accepted code (BR28)
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT admin_mfa_credentials_account_fk FOREIGN KEY (account_id)
        REFERENCES admin_accounts (id) ON DELETE CASCADE,
    CONSTRAINT admin_mfa_credentials_secret_ck CHECK (char_length(secret_encrypted) BETWEEN 1 AND 1000),
    CONSTRAINT admin_mfa_credentials_key_id_ck CHECK (key_id ~ '^[0-9a-f]{16}$'),
    CONSTRAINT admin_mfa_credentials_step_ck CHECK (last_used_step >= 0)
);

CREATE TABLE admin_mfa_recovery_codes (
    id          UUID PRIMARY KEY,
    account_id  UUID NOT NULL,
    code_hash   BYTEA NOT NULL,                -- SHA-256 of 80 random bits; the code is never stored
    used_at     TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT admin_mfa_recovery_codes_account_fk FOREIGN KEY (account_id)
        REFERENCES admin_mfa_credentials (account_id) ON DELETE CASCADE,
    -- Also the index of the lookup and of the foreign key.
    CONSTRAINT admin_mfa_recovery_codes_code_uq UNIQUE (account_id, code_hash),
    CONSTRAINT admin_mfa_recovery_codes_hash_ck CHECK (octet_length(code_hash) = 32)
);

-- Least privilege (S17): DELETE for the reset and the renewal, UPDATE only on the columns that the code writes.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        REVOKE ALL ON admin_mfa_credentials, admin_mfa_recovery_codes FROM aksara_app;
        GRANT SELECT, INSERT, DELETE ON admin_mfa_credentials, admin_mfa_recovery_codes TO aksara_app;
        GRANT UPDATE (secret_encrypted, key_id, confirmed_at, last_used_step, created_at)
            ON admin_mfa_credentials TO aksara_app;
        GRANT UPDATE (used_at) ON admin_mfa_recovery_codes TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: admin MFA grants are not applied (S17)';
    END IF;
END
$$;
