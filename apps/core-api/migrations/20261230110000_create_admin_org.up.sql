-- Global tables of the Internal Admin organization (no Tenant, ADR 0020). A Division never isolates data: it
-- only groups the internal team. A Role is one Division with one Position and holds the permission keys.
-- Delete strategy: hard, only for a row that nothing uses (RESTRICT); the audit row keeps its values. Key rows
-- are replaced on a key set change. See docs/modules/admin-accounts/data.md.
-- CASCADE admin_role_permissions: a key row has no meaning without its Role.
--
-- Lock order: structure lock, Super Admin lock, Division, Position, Role, `admin_accounts`, `admin_sessions`.
CREATE TYPE admin_org_status AS ENUM ('active', 'inactive');

CREATE TABLE admin_divisions (
    id          UUID PRIMARY KEY,
    parent_id   UUID,                          -- NULL for a top Division; the service refuses a cycle
    name        TEXT NOT NULL,
    status      admin_org_status NOT NULL DEFAULT 'active',
    is_system   BOOLEAN NOT NULL DEFAULT false, -- made by create-admin only (OR8)
    version     INT NOT NULL DEFAULT 1,         -- optimistic lock (D12)
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT admin_divisions_parent_fk FOREIGN KEY (parent_id)
        REFERENCES admin_divisions (id) ON DELETE RESTRICT,
    CONSTRAINT admin_divisions_parent_ck CHECK (parent_id <> id),
    CONSTRAINT admin_divisions_name_ck CHECK (name = btrim(name) AND char_length(name) BETWEEN 1 AND 100),
    CONSTRAINT admin_divisions_version_ck CHECK (version >= 1)
);
-- OR2: unique among siblings, the top Divisions included. Leads with parent_id, so it serves the foreign key.
CREATE UNIQUE INDEX admin_divisions_sibling_name_uq ON admin_divisions (parent_id, lower(name)) NULLS NOT DISTINCT;

CREATE TABLE admin_positions (
    id                 UUID PRIMARY KEY,
    name               TEXT NOT NULL,
    rank               INT,                             -- 1 is the highest; a system Position has none
    is_cross_division  BOOLEAN NOT NULL DEFAULT false,
    is_system          BOOLEAN NOT NULL DEFAULT false,  -- its Roles hold every key (OR8)
    version            INT NOT NULL DEFAULT 1,          -- optimistic lock (D12)
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT admin_positions_rank_uq UNIQUE (rank) DEFERRABLE INITIALLY IMMEDIATE,
    CONSTRAINT admin_positions_system_rank_ck CHECK (is_system = (rank IS NULL)),
    CONSTRAINT admin_positions_rank_ck CHECK (rank >= 1),
    CONSTRAINT admin_positions_name_ck CHECK (name = btrim(name) AND char_length(name) BETWEEN 1 AND 100),
    CONSTRAINT admin_positions_version_ck CHECK (version >= 1)
);
CREATE UNIQUE INDEX admin_positions_name_uq ON admin_positions (lower(name));

CREATE TABLE admin_roles (
    id           UUID PRIMARY KEY,
    division_id  UUID NOT NULL,
    position_id  UUID NOT NULL,
    version      INT NOT NULL DEFAULT 1, -- optimistic lock (D12)
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT admin_roles_division_fk FOREIGN KEY (division_id)
        REFERENCES admin_divisions (id) ON DELETE RESTRICT,
    CONSTRAINT admin_roles_position_fk FOREIGN KEY (position_id)
        REFERENCES admin_positions (id) ON DELETE RESTRICT,
    CONSTRAINT admin_roles_pair_uq UNIQUE (division_id, position_id),
    CONSTRAINT admin_roles_version_ck CHECK (version >= 1)
);
CREATE INDEX admin_roles_position_idx ON admin_roles (position_id);

CREATE TABLE admin_role_permissions (
    role_id         UUID NOT NULL,
    permission_key  TEXT NOT NULL,           -- "<module>:<action>"; unknown keys are ignored on load
    PRIMARY KEY (role_id, permission_key),
    CONSTRAINT admin_role_permissions_role_fk FOREIGN KEY (role_id)
        REFERENCES admin_roles (id) ON DELETE CASCADE,
    CONSTRAINT admin_role_permissions_key_ck
        CHECK (permission_key ~ '^[a-z][a-z0-9_]*:[a-z][a-z0-9_]*$')
);

-- OR8, D13: no path changes or deletes a system record, and a system Role holds no key row (it holds every key).
-- A row never becomes a system row by an UPDATE either.
CREATE FUNCTION admin_refuse_system_record() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.is_system OR (TG_OP = 'UPDATE' AND NEW.is_system) THEN
        RAISE EXCEPTION USING ERRCODE = 'check_violation', MESSAGE = 'system_record';
    END IF;
    RETURN CASE TG_OP WHEN 'DELETE' THEN OLD ELSE NEW END;
END
$$;
CREATE TRIGGER admin_divisions_system_guard BEFORE UPDATE OR DELETE ON admin_divisions
    FOR EACH ROW EXECUTE FUNCTION admin_refuse_system_record();
CREATE TRIGGER admin_positions_system_guard BEFORE UPDATE OR DELETE ON admin_positions
    FOR EACH ROW EXECUTE FUNCTION admin_refuse_system_record();

CREATE FUNCTION admin_refuse_system_role() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    positions UUID[];
BEGIN
    IF TG_TABLE_NAME = 'admin_role_permissions' THEN
        positions := ARRAY(SELECT position_id FROM admin_roles WHERE id = NEW.role_id);
    ELSIF TG_OP = 'INSERT' THEN
        -- create-admin runs as the table owner; the app never makes a system Role.
        IF current_user <> 'aksara_app' THEN
            RETURN NEW;
        END IF;
        positions := ARRAY[NEW.position_id];
    ELSIF TG_OP = 'UPDATE' THEN
        positions := ARRAY[OLD.position_id, NEW.position_id];
    ELSE
        positions := ARRAY[OLD.position_id];
    END IF;
    IF EXISTS (SELECT 1 FROM admin_positions WHERE id = ANY(positions) AND is_system) THEN
        RAISE EXCEPTION USING ERRCODE = 'check_violation', MESSAGE = 'system_record';
    END IF;
    RETURN CASE TG_OP WHEN 'DELETE' THEN OLD ELSE NEW END;
END
$$;
CREATE TRIGGER admin_roles_system_guard BEFORE INSERT OR UPDATE OR DELETE ON admin_roles
    FOR EACH ROW EXECUTE FUNCTION admin_refuse_system_role();
CREATE TRIGGER admin_role_permissions_system_guard BEFORE INSERT OR UPDATE ON admin_role_permissions
    FOR EACH ROW EXECUTE FUNCTION admin_refuse_system_role();

-- Least privilege (S17 pattern, see the audit_logs migration). The runtime role owns nothing and gets no
-- TRUNCATE. INSERT and UPDATE only on the columns that the code writes; a new column needs its own GRANT.
-- `is_system` is never written by the app (create-admin connects as the owner), and the pair of a Role never changes. The role exists only on deployed databases and on a local cluster that
-- ran `createuser --no-login aksara_app`.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app') THEN
        REVOKE ALL ON admin_divisions, admin_positions, admin_roles, admin_role_permissions FROM aksara_app;
        GRANT SELECT, DELETE ON admin_divisions, admin_positions, admin_roles, admin_role_permissions
            TO aksara_app;
        GRANT INSERT ON admin_roles, admin_role_permissions TO aksara_app;
        GRANT INSERT (id, parent_id, name) ON admin_divisions TO aksara_app;
        GRANT INSERT (id, name, rank, is_cross_division) ON admin_positions TO aksara_app;
        GRANT UPDATE (parent_id, name, status, version, updated_at) ON admin_divisions TO aksara_app;
        GRANT UPDATE (name, rank, is_cross_division, version, updated_at) ON admin_positions TO aksara_app;
        GRANT UPDATE (version, updated_at) ON admin_roles TO aksara_app;
    ELSE
        RAISE WARNING 'role aksara_app not found: admin org grants are not applied (S17)';
    END IF;
END
$$;
