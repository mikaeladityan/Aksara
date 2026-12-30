# Template 01 — Migration and `model.rs`

Example: `event_packages` with **soft delete** (D11). `event_packages` is a global table without
`tenant_id`. A Tenant-owned table adds `tenant_id UUID NOT NULL`, a composite FK, and the Tenant
filter in every query (S09). [Certain] `Actor` has no Tenant yet, so a Tenant-owned module is
blocked until the Portal session carries the Lembaga (`docs/prd/portal.md`); say so in the plan.

For a hard-delete table, drop `deleted_at`,
the partial `WHERE` clauses, and the `_deleted` table. For a never-delete table, also drop the
delete endpoint and use a status column instead.

## `apps/core-api/migrations/<timestamp>_create_event_packages.up.sql`

```sql
-- Delete strategy: soft delete (D11).
-- Retention: archive after 30 days, purge archive after 365 days (worker schedule retention.soft_delete).
CREATE TABLE event_packages (
    id          UUID PRIMARY KEY,                              -- Uuid::now_v7() from the app
    code         TEXT NOT NULL CHECK (char_length(code) BETWEEN 1 AND 64),
    name        TEXT NOT NULL CHECK (char_length(name) BETWEEN 1 AND 200),
    price       BIGINT NOT NULL CHECK (price >= 0),            -- rupiah (D07)
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at  TIMESTAMPTZ
);

-- Active rows only, so deleted rows never slow down normal queries (D11).
CREATE UNIQUE INDEX event_packages_code_active_uq ON event_packages (code) WHERE deleted_at IS NULL;
-- One index per sort key of the list (D02, D10): the sort column, then id.
CREATE INDEX event_packages_created_active_idx ON event_packages (created_at, id) WHERE deleted_at IS NULL;
CREATE INDEX event_packages_name_active_idx ON event_packages (name, id) WHERE deleted_at IS NULL;
-- Serves the retention job only.
CREATE INDEX event_packages_deleted_at_idx ON event_packages (deleted_at) WHERE deleted_at IS NOT NULL;

-- Cold storage. Same columns in the same order, plus archived_at. No foreign keys.
CREATE TABLE event_packages_deleted (
    id          UUID PRIMARY KEY,
    code         TEXT NOT NULL,
    name        TEXT NOT NULL,
    price       BIGINT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL,
    updated_at  TIMESTAMPTZ NOT NULL,
    deleted_at  TIMESTAMPTZ NOT NULL,
    archived_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX event_packages_deleted_archived_at_idx ON event_packages_deleted (archived_at);
```

The `CHECK` constraints repeat the DTO validation on purpose. The database is the last line of
defense for data written by jobs, scripts, and future code paths.

## `apps/core-api/migrations/<timestamp>_create_event_packages.down.sql`

```sql
DROP TABLE event_packages_deleted;
DROP TABLE event_packages;
```

## `model.rs`

```rust
use time::OffsetDateTime;
use uuid::Uuid;

/// Active row of `event_packages`. Private to the module; never serialized (H04).
/// `deleted_at` is not selected: normal queries read active rows only.
/// `FromRow` serves the list query, which `QueryBuilder` builds at run time.
#[derive(Debug, sqlx::FromRow)]
pub(super) struct EventPackage {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub price: i64,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}
```

Field names and types must match the `SELECT` column list exactly; `query_as!` checks this at
compile time.
