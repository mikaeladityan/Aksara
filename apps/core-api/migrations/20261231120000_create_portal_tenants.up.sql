-- The Lembaga, its members, and its invitations (docs/modules/lembaga/data.md). In code a Lembaga is a Tenant.
-- `tenants` has no tenant_id, so it has no policy: the service reads it only by an id that comes from an own
-- membership, an own invitation, or the deletion job (ADR 0022).
-- Delete strategy (D11):
--   tenants: hard, 30 days after closed_at (BR21). closed_at is a state of the Lembaga, not a soft delete.
--   portal_members: hard, at a leave or a removal; the history is in audit_logs.
--   portal_invitations: hard, 7 days after ended_at.
--   portal_invitation_sends: hard, 2 days after sent_at; a counter, no history.
-- Every foreign key to tenants from these tables is RESTRICT, so a forgotten table stops the deletion.
-- D15: the running release reads none of the new columns (both nullable), and the CHECK on kind only grows.
SET LOCAL lock_timeout = '5s';

CREATE TABLE tenants (
    id          UUID NOT NULL,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL,
    city_code   TEXT NOT NULL,          -- a regency or city of the list in apps/core-api
    version     INT NOT NULL DEFAULT 1,
    closed_at   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT tenants_pk PRIMARY KEY (id),
    CONSTRAINT tenants_name_ck CHECK (name = btrim(name) AND char_length(name) BETWEEN 3 AND 100),
    CONSTRAINT tenants_kind_ck CHECK (kind IN ('school', 'campus', 'course', 'company', 'committee', 'other')),
    CONSTRAINT tenants_city_code_ck CHECK (city_code ~ '^[0-9]{2}\.[0-9]{2}$'),
    CONSTRAINT tenants_version_ck CHECK (version >= 1)
);
-- The deletion job.
CREATE INDEX tenants_closed_idx ON tenants (closed_at) WHERE closed_at IS NOT NULL;

CREATE TABLE portal_members (
    tenant_id   UUID NOT NULL,
    id          UUID NOT NULL,
    account_id  UUID NOT NULL,
    roles       TEXT[] NOT NULL,
    owner_slot  SMALLINT,               -- one of three seats of an account as Pemilik (BR2)
    version     INT NOT NULL DEFAULT 1,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),   -- joined_at
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_members_pk PRIMARY KEY (tenant_id, id),
    CONSTRAINT portal_members_account_uq UNIQUE (tenant_id, account_id),
    -- A limit of the account across Lembaga, so it does not start with tenant_id (ADR 0022).
    CONSTRAINT portal_members_seat_uq UNIQUE (account_id, owner_slot),
    CONSTRAINT portal_members_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenants (id) ON DELETE RESTRICT,
    CONSTRAINT portal_members_account_fk FOREIGN KEY (account_id) REFERENCES portal_accounts (id) ON DELETE RESTRICT,
    -- Not empty, only the five roles, and no role twice: each one counts once.
    CONSTRAINT portal_members_roles_ck CHECK (
        cardinality(roles) >= 1
        AND cardinality(roles) = ('owner' = ANY (roles))::int + ('admin' = ANY (roles))::int
            + ('operator' = ANY (roles))::int + ('teacher' = ANY (roles))::int + ('proctor' = ANY (roles))::int
    ),
    CONSTRAINT portal_members_owner_slot_ck CHECK (
        (owner_slot IS NOT NULL) = ('owner' = ANY (roles)) AND (owner_slot IS NULL OR owner_slot BETWEEN 1 AND 3)
    ),
    CONSTRAINT portal_members_version_ck CHECK (version >= 1)
);
CREATE INDEX portal_members_joined_idx ON portal_members (tenant_id, created_at, id);
CREATE INDEX portal_members_account_idx ON portal_members (account_id);

CREATE TABLE portal_invitations (
    tenant_id   UUID NOT NULL,
    id          UUID NOT NULL,
    email       TEXT NOT NULL,          -- stored in lower case
    roles       TEXT[] NOT NULL,
    invited_by  UUID NOT NULL,
    status      TEXT NOT NULL DEFAULT 'open',
    expires_at  TIMESTAMPTZ NOT NULL,
    ended_at    TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_invitations_pk PRIMARY KEY (tenant_id, id),
    CONSTRAINT portal_invitations_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenants (id) ON DELETE RESTRICT,
    CONSTRAINT portal_invitations_invited_by_fk FOREIGN KEY (invited_by)
        REFERENCES portal_accounts (id) ON DELETE RESTRICT,
    CONSTRAINT portal_invitations_email_ck CHECK (email = lower(email) AND char_length(email) BETWEEN 3 AND 254),
    CONSTRAINT portal_invitations_roles_ck CHECK (
        cardinality(roles) >= 1
        AND cardinality(roles) = ('owner' = ANY (roles))::int + ('admin' = ANY (roles))::int
            + ('operator' = ANY (roles))::int + ('teacher' = ANY (roles))::int + ('proctor' = ANY (roles))::int
    ),
    CONSTRAINT portal_invitations_status_ck CHECK (status IN ('open', 'accepted', 'declined', 'withdrawn', 'expired')),
    CONSTRAINT portal_invitations_ended_ck CHECK ((status = 'open') = (ended_at IS NULL))
);
-- One open invitation per email and Lembaga (BR9).
CREATE UNIQUE INDEX portal_invitations_open_email_uq ON portal_invitations (tenant_id, email) WHERE status = 'open';
CREATE INDEX portal_invitations_email_idx ON portal_invitations (email) WHERE status = 'open';
CREATE INDEX portal_invitations_expires_idx ON portal_invitations (tenant_id, expires_at, id) WHERE status = 'open';
CREATE INDEX portal_invitations_ended_idx ON portal_invitations (ended_at);
CREATE INDEX portal_invitations_invited_by_idx ON portal_invitations (invited_by);

CREATE TABLE portal_invitation_sends (
    tenant_id   UUID NOT NULL,
    id          UUID NOT NULL,
    sent_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT portal_invitation_sends_pk PRIMARY KEY (tenant_id, id),
    CONSTRAINT portal_invitation_sends_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenants (id) ON DELETE RESTRICT
);
CREATE INDEX portal_invitation_sends_sent_idx ON portal_invitation_sends (tenant_id, sent_at);

-- Row level security (ADR 0019), and the two read policies for own rows (ADR 0022).
ALTER TABLE portal_members ENABLE ROW LEVEL SECURITY;
ALTER TABLE portal_members FORCE ROW LEVEL SECURITY;
CREATE POLICY portal_members_tenant ON portal_members
    USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
CREATE POLICY portal_members_own ON portal_members FOR SELECT
    USING (account_id = (SELECT nullif(current_setting('app.account_id', true), '')::uuid));

ALTER TABLE portal_invitations ENABLE ROW LEVEL SECURITY;
ALTER TABLE portal_invitations FORCE ROW LEVEL SECURITY;
CREATE POLICY portal_invitations_tenant ON portal_invitations
    USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
CREATE POLICY portal_invitations_own ON portal_invitations FOR SELECT
    USING (email = (SELECT nullif(current_setting('app.account_email', true), '')));

ALTER TABLE portal_invitation_sends ENABLE ROW LEVEL SECURITY;
ALTER TABLE portal_invitation_sends FORCE ROW LEVEL SECURITY;
CREATE POLICY portal_invitation_sends_tenant ON portal_invitation_sends
    USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));

-- One Pemilik stays (BR6, D13). Deferred, so a swap inside one transaction passes. It locks the `tenants`
-- row, so two commits check one after the other; the service already holds this lock. No row: the same
-- commit removed the Lembaga (the deletion job), so it passes.
CREATE FUNCTION portal_members_keep_owner() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    PERFORM 1 FROM tenants WHERE id = OLD.tenant_id FOR NO KEY UPDATE;
    IF NOT FOUND THEN
        RETURN NULL;
    END IF;
    -- A statement of its own, so it sees what the holder of the lock committed.
    IF NOT EXISTS (SELECT 1 FROM portal_members WHERE tenant_id = OLD.tenant_id AND 'owner' = ANY (roles)) THEN
        RAISE EXCEPTION 'a Lembaga needs one Pemilik'
            USING ERRCODE = 'check_violation', CONSTRAINT = 'portal_members_last_owner_ck';
    END IF;
    RETURN NULL;
END
$$;
CREATE CONSTRAINT TRIGGER portal_members_last_owner AFTER UPDATE OR DELETE ON portal_members
    DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION portal_members_keep_owner();

-- The session holds the active Lembaga (BR15). Only the sessions and accounts that name one are indexed.
ALTER TABLE portal_sessions ADD COLUMN active_tenant_id UUID;
ALTER TABLE portal_sessions ADD CONSTRAINT portal_sessions_active_tenant_fk
    FOREIGN KEY (active_tenant_id) REFERENCES tenants (id) ON DELETE SET NULL;
CREATE INDEX portal_sessions_active_tenant_idx ON portal_sessions (active_tenant_id)
    WHERE active_tenant_id IS NOT NULL;
ALTER TABLE portal_accounts ADD COLUMN last_tenant_id UUID;
ALTER TABLE portal_accounts ADD CONSTRAINT portal_accounts_last_tenant_fk
    FOREIGN KEY (last_tenant_id) REFERENCES tenants (id) ON DELETE SET NULL;
CREATE INDEX portal_accounts_last_tenant_idx ON portal_accounts (last_tenant_id)
    WHERE last_tenant_id IS NOT NULL;

ALTER TABLE portal_mail_requests DROP CONSTRAINT portal_mail_requests_kind_ck;
ALTER TABLE portal_mail_requests ADD CONSTRAINT portal_mail_requests_kind_ck
    CHECK (kind IN ('registration', 'password_reset', 'invitation'));

-- Least privilege (S17): only the verbs and columns that the code writes. No TRUNCATE.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        REVOKE ALL ON tenants, portal_members, portal_invitations, portal_invitation_sends FROM aksara_app;
        GRANT SELECT, INSERT, DELETE ON tenants, portal_members, portal_invitations, portal_invitation_sends
            TO aksara_app;
        GRANT UPDATE (name, kind, city_code, version, closed_at, updated_at) ON tenants TO aksara_app;
        GRANT UPDATE (roles, owner_slot, version, updated_at) ON portal_members TO aksara_app;
        GRANT UPDATE (status, expires_at, ended_at, updated_at) ON portal_invitations TO aksara_app;
        GRANT UPDATE (active_tenant_id) ON portal_sessions TO aksara_app;
        GRANT UPDATE (last_tenant_id) ON portal_accounts TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: portal_tenants grants are not applied (S17)';
    END IF;
END
$$;
