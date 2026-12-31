-- Portal accounts and their sign-in state (docs/modules/portal-auth/data.md). No table has a Tenant:
-- a Portal account lives above the Lembaga (ADR 0015).
-- Delete strategy (D11):
--   portal_accounts, portal_identities: never in this module; the deletion of an account gets its own design.
--   portal_registrations: hard, on confirmation, on a Google sign-up, or 7 days after requested_at.
--   portal_password_resets: hard, on use or by the daily purge after expires_at.
--   portal_mail_requests: hard, by the daily purge 1 day after last_sent_at.
--   mail_deliveries: hard, by the daily purge 30 days after claimed_at.
--   portal_sessions: hard, by the daily purge 30 days after the end; history stays in audit_logs.
-- No link token and no raw password is stored (ADR 0021).
-- CASCADE portal_sessions: a session cannot outlive its account.
CREATE TABLE portal_accounts (
    id                   UUID NOT NULL,
    email                TEXT NOT NULL,   -- stored in lower case
    name                 TEXT NOT NULL,
    password_hash        TEXT,            -- NULL for an account that came from Google
    password_changed_at  TIMESTAMPTZ,
    failed_login_count   SMALLINT NOT NULL DEFAULT 0,
    locked_until         TIMESTAMPTZ,
    last_login_at        TIMESTAMPTZ,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_accounts_pk PRIMARY KEY (id),
    CONSTRAINT portal_accounts_email_uq UNIQUE (email),
    CONSTRAINT portal_accounts_email_ck CHECK (email = lower(email) AND char_length(email) BETWEEN 3 AND 254),
    CONSTRAINT portal_accounts_name_ck CHECK (name = btrim(name) AND char_length(name) BETWEEN 1 AND 120),
    CONSTRAINT portal_accounts_password_hash_ck CHECK (password_hash LIKE '$argon2id$%'),
    CONSTRAINT portal_accounts_password_pair_ck CHECK ((password_hash IS NULL) = (password_changed_at IS NULL)),
    CONSTRAINT portal_accounts_failed_login_count_ck CHECK (failed_login_count >= 0)
) WITH (fillfactor = 90);  -- room for HOT updates of the lockout and login-time columns

CREATE TABLE portal_identities (
    provider    TEXT NOT NULL,
    subject     TEXT NOT NULL,            -- the `sub` of the provider
    account_id  UUID NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_identities_pk PRIMARY KEY (provider, subject),
    CONSTRAINT portal_identities_account_provider_uq UNIQUE (account_id, provider),
    CONSTRAINT portal_identities_account_fk FOREIGN KEY (account_id)
        REFERENCES portal_accounts (id) ON DELETE RESTRICT,
    CONSTRAINT portal_identities_provider_ck CHECK (provider = 'google'),
    CONSTRAINT portal_identities_subject_ck CHECK (char_length(subject) BETWEEN 1 AND 255)
);

CREATE TABLE portal_registrations (
    id            UUID NOT NULL,          -- new for every request, so an older link is dead
    email         TEXT NOT NULL,
    name          TEXT NOT NULL,
    requested_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at    TIMESTAMPTZ NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_registrations_pk PRIMARY KEY (id),
    CONSTRAINT portal_registrations_email_uq UNIQUE (email),
    CONSTRAINT portal_registrations_email_ck CHECK (email = lower(email) AND char_length(email) BETWEEN 3 AND 254),
    CONSTRAINT portal_registrations_name_ck CHECK (name = btrim(name) AND char_length(name) BETWEEN 1 AND 120),
    CONSTRAINT portal_registrations_expires_ck CHECK (expires_at > requested_at)
);
CREATE INDEX portal_registrations_requested_idx ON portal_registrations (requested_at);

CREATE TABLE portal_password_resets (
    account_id    UUID NOT NULL,          -- one open reset per account
    id            UUID NOT NULL,          -- new for every request
    requested_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at    TIMESTAMPTZ NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_password_resets_pk PRIMARY KEY (account_id),
    CONSTRAINT portal_password_resets_id_uq UNIQUE (id),
    CONSTRAINT portal_password_resets_account_fk FOREIGN KEY (account_id)
        REFERENCES portal_accounts (id) ON DELETE RESTRICT,
    CONSTRAINT portal_password_resets_expires_ck CHECK (expires_at > requested_at)
);
CREATE INDEX portal_password_resets_expires_idx ON portal_password_resets (expires_at);

-- The slot of one mail kind for one address (BR21, BR27). Also written for an unknown address, so
-- both cases cost the same.
CREATE TABLE portal_mail_requests (
    kind               TEXT NOT NULL,
    email_hash         BYTEA NOT NULL,    -- SHA-256 of the lower-case address
    last_sent_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    window_started_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    sent_count         SMALLINT NOT NULL,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_mail_requests_pk PRIMARY KEY (kind, email_hash),
    CONSTRAINT portal_mail_requests_kind_ck CHECK (kind IN ('registration', 'password_reset')),
    CONSTRAINT portal_mail_requests_email_hash_ck CHECK (octet_length(email_hash) = 32),
    CONSTRAINT portal_mail_requests_sent_count_ck CHECK (sent_count >= 1)
);
CREATE INDEX portal_mail_requests_sent_idx ON portal_mail_requests (last_sent_at);

-- One row per mail that left or may have left (J03). No address and no text.
CREATE TABLE mail_deliveries (
    mail_id     UUID NOT NULL,
    claimed_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT mail_deliveries_pk PRIMARY KEY (mail_id)
);
CREATE INDEX mail_deliveries_claimed_idx ON mail_deliveries (claimed_at);

CREATE TABLE portal_sessions (
    id            UUID NOT NULL,          -- the token `sid`
    account_id    UUID NOT NULL,
    ip            INET,
    user_agent    TEXT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at    TIMESTAMPTZ NOT NULL,
    revoked_at    TIMESTAMPTZ,
    CONSTRAINT portal_sessions_pk PRIMARY KEY (id),
    CONSTRAINT portal_sessions_account_fk FOREIGN KEY (account_id)
        REFERENCES portal_accounts (id) ON DELETE CASCADE,
    CONSTRAINT portal_sessions_user_agent_ck CHECK (char_length(user_agent) <= 500),
    CONSTRAINT portal_sessions_expires_ck CHECK (expires_at > created_at),
    CONSTRAINT portal_sessions_last_seen_ck CHECK (last_seen_at >= created_at),
    CONSTRAINT portal_sessions_revoked_ck CHECK (revoked_at IS NULL OR revoked_at >= created_at)
) WITH (fillfactor = 80, autovacuum_vacuum_scale_factor = 0.05);
-- List, oldest-first trim above 10, and the foreign key.
CREATE INDEX portal_sessions_account_idx ON portal_sessions (account_id, created_at);
CREATE INDEX portal_sessions_expires_idx ON portal_sessions (expires_at);
CREATE INDEX portal_sessions_revoked_idx ON portal_sessions (revoked_at) WHERE revoked_at IS NOT NULL;

-- Least privilege (S17): only the verbs and columns that the code writes. No TRUNCATE.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        REVOKE ALL ON portal_accounts, portal_identities, portal_registrations, portal_password_resets,
                      portal_mail_requests, mail_deliveries, portal_sessions FROM aksara_app;
        GRANT SELECT, INSERT ON portal_accounts, portal_identities TO aksara_app;
        GRANT UPDATE (password_hash, password_changed_at, failed_login_count, locked_until, last_login_at, updated_at)
            ON portal_accounts TO aksara_app;
        GRANT SELECT, INSERT, DELETE ON portal_registrations, portal_password_resets, portal_mail_requests,
                                        mail_deliveries, portal_sessions TO aksara_app;
        GRANT UPDATE (id, name, requested_at, expires_at) ON portal_registrations TO aksara_app;
        GRANT UPDATE (id, requested_at, expires_at) ON portal_password_resets TO aksara_app;
        GRANT UPDATE (last_sent_at, window_started_at, sent_count) ON portal_mail_requests TO aksara_app;
        GRANT UPDATE (last_seen_at, revoked_at) ON portal_sessions TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: portal_auth grants are not applied (S17)';
    END IF;
END
$$;
