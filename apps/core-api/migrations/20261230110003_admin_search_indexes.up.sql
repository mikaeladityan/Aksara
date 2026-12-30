-- Search indexes of the admin-accounts module (docs/modules/admin-accounts/data.md → Data rules).
-- No table and no delete strategy change. pg_trgm is a trusted extension, so the database owner
-- creates it without a superuser (docs/deploy/env.md → Database roles).
CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- Every `ILIKE '%…%'` search of the Accounts list (D02, S22; BR12, BR12a). The organization tables hold at
-- most a few thousand rows by the limits of ADR 0020, so they need no search index.
CREATE INDEX admin_accounts_name_trgm_idx ON admin_accounts USING gin (name gin_trgm_ops);
CREATE INDEX admin_accounts_email_trgm_idx ON admin_accounts USING gin (email gin_trgm_ops);

-- One B-tree per list sort key: without it every page sorts the whole table.
CREATE INDEX admin_accounts_name_id_idx ON admin_accounts (name, id);
CREATE INDEX admin_accounts_created_id_idx ON admin_accounts (created_at, id);
