# Rules D — Data and SQL

How-to details (commands, query syntax, troubleshooting) live in the `backend-database` skill.
This file states the rules and why they exist.

## D01 — Migrations

- Create with `sqlx migrate add -r <name>` (reversible: `.up.sql` + `.down.sql`).
- One logical change per migration, so a revert removes exactly one change.
- Run `sqlx migrate info`, then `sqlx migrate revert`, then `sqlx migrate run` before you commit.
  Revert only when the top installed migration is the one you mean. A down script that
  was never run is a down script that does not work.
- Never edit a migration after merge. Its checksum is stored in `_sqlx_migrations`, and other
  environments fail to migrate. Write a new migration.

## D02 — Indexes

- Postgres does not index foreign keys automatically. Add an index for each FK column.
- Index the columns of `WHERE`, `JOIN`, and `ORDER BY` for queries on list pages, lookups, and
  reports. A composite index follows the query: equality columns first, then the sort column.
- Text search with `ILIKE '%x%'` needs a `pg_trgm` GIN index. The DTO requires a term with at
  least 3 letters or digits in a row. A trigram index cannot serve a shorter term. Reuse
  `platform::search`: `validate_search` on the DTO field, `trimmed_search` in the handler, and
  `escape_like` on the pattern.
- Large existing tables: `CREATE INDEX CONCURRENTLY` in its own migration with
  `-- no-transaction` as the first line.

## D03 — Transactions

Two or more writes that must succeed together run in one transaction. That includes the
audit entry (S02).

```rust
let mut tx = self.db.begin().await?;
let invoice = repository::insert_invoice(&mut *tx, &data).await?;
repository::insert_lines(&mut tx, invoice.id, &lines).await?;
audit::record(&mut *tx, AuditEntry::new(actor, "invoices.create", invoice.id)).await?;
tx.commit().await?;
```

- A transaction that is dropped without `commit()` rolls back. `?` is safe.
- Do not call external services (HTTP, email) while a transaction is open. Locks stay held.
  - Exception: the outbox relay pushes to Redis inside its batch transaction
    (`../../../backend-jobs/references/outbox.md`). The row locks stop a second relay from
    sending the same rows, and `sent_at` commits only after the push (at-least-once delivery).
    The batch is small and the push is a local Redis call.
- For large batches, commit per chunk (for example 500 rows) instead of one huge transaction.

## D04 — No string-built SQL

```rust
// ❌ SQL injection; sqlx 0.9 also rejects a non-'static String here
sqlx::query(&format!("SELECT * FROM event_packages WHERE name = '{name}'"))

// ✅ compile-time checked, parameterized
sqlx::query_as!(EventPackage, "SELECT ... FROM event_packages WHERE name = $1", name)

// ✅ dynamic filters: every value goes through push_bind
qb.push(" AND name ILIKE ").push_bind(format!("%{name}%"));
```

`AssertSqlSafe` is allowed only for SQL text that contains no user input, with a comment.

## D05 — Sort whitelist

Column names cannot be bind parameters. Map an enum to a fixed SQL fragment:

```rust
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EventPackageSort { CreatedAt, Name, Price }

impl EventPackageSort {
    fn sql(self) -> &'static str {
        match self {
            Self::CreatedAt => "created_at",
            Self::Name => "name",
            Self::Price => "price",
        }
    }
}
qb.push(" ORDER BY ").push(sort.sql()).push(" DESC");
```

For list endpoints, implement `platform::pagination::SortKey` on the enum instead. `Sort::parse`
reads `name` / `-name` from the query and rejects unknown keys with 400 (D10).

## D06 — `.sqlx/` stays in sync

CI compiles with `SQLX_OFFLINE=true`. A stale `.sqlx/` breaks the build for everyone.
Run `cargo sqlx prepare --workspace -- --all-targets --all-features` after any `query!` change and commit the folder.

## D07 — Types

| Data | Postgres | Rust | Why |
|---|---|---|---|
| Money | `BIGINT` (rupiah / minor unit) | `i64` | Floats round; `0.1 + 0.2 != 0.3` |
| Rate, percentage with decimals | `NUMERIC(p,s)` | `rust_decimal::Decimal` | Exact decimal arithmetic |
| Timestamp | `TIMESTAMPTZ` | `time::OffsetDateTime` (UTC) | No time-zone ambiguity |
| Calendar date | `DATE` | `time::Date` | A date is not a timestamp |
| Id | `UUID` | `Uuid::now_v7()` | Time-ordered, works with keyset pagination |
| Client IP | `inet` | `std::net::IpAddr` | Valid by type; `inet` supports range checks |
| Status / kind | Postgres `ENUM` | Rust enum + `sqlx::Type` | Invalid values cannot exist (G12) |
| Free-form metadata | `JSONB` | `serde_json::Value` or typed struct | Only for data with no fixed shape |

Every table has `created_at` and `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`.
Every `UPDATE` sets `updated_at = now()`.
A timestamp that a `CHECK` compares with a value another transaction wrote uses
`clock_timestamp()`, not `now()`. `now()` is the transaction start, so a parallel
writer's `now()` can be earlier than a row this transaction already saw.

Money in Rust code is `i64` whole rupiah with `checked_*` arithmetic only (S12). A shared `Money` type is planned: it
arrives in `crates/platform` with the first billing feature.

## D08 — Atomic counters

```rust
// ❌ two requests read 5, both write 4
let p = find(id).await?; update_quota(id, p.quota - 1).await?;

// ✅ the database serializes it; 0 rows affected = not enough quota
UPDATE event_packages SET quota = quota - $2, updated_at = now()
WHERE id = $1 AND quota >= $2
```

For multi-row decisions, lock first with `SELECT ... FOR UPDATE` inside the transaction.

## D09 — No N+1

```rust
// ❌ one query per order
for order in &orders { lines.push(repository::lines_for(&self.db, order.id).await?); }

// ✅ one query, group in Rust
let lines = repository::lines_for_orders(&self.db, &order_ids).await?; // WHERE order_id = ANY($1)
```

Bulk insert uses `INSERT ... SELECT * FROM UNNEST($1::uuid[], $2::text[], ...)`.

## D10 — Pagination

List endpoints use keyset pagination with a default page size of 20 and a maximum of 100.
`OFFSET` gets slower as the offset grows and skips or repeats rows when data changes between
pages. Use `platform::pagination`:

- `Sort::parse` + a `SortKey` enum whitelist the sort (D05).
- `Cursor::decode` reads the opaque cursor. A cursor for another sort, or with a value of
  another type than `SortKey::kind`, is 400 (never a Postgres type error and a 500).
- `Cursor::push_after` adds `(column, id) < ($value, $id)` (`>` for ascending). The row
  comparison keeps rows with equal sort values. An id-only cursor (`id < $cursor`) with a
  user sort skips or repeats them.
- `Sort::push_order_and_limit` orders by the column, then `id`, and fetches `limit + 1` rows.
- `CursorPage::from_rows` cuts the extra row and builds `next_cursor`.

Sort columns are `NOT NULL` and have a `(column, id)` index. An equality column that every
query of the list filters on may lead the index; a unique sort column needs no `id`. Template:
`backend-module/templates/03-repository.md`.

List cost (ADR 0011):

- The service reads the page inside `platform::db::begin_list_read`: one `REPEATABLE READ, READ ONLY`
  snapshot, a 5 s `statement_timeout`, and `force_custom_plan`. Then it commits. A cancelled
  statement maps to 504 `timeout` through `db::app_error`. The list operation documents 504.
- A list with `q` runs the hybrid search, at most two statements. Step 1 walks
  `SEARCH_WINDOW` rows of the sort index after the cursor and filters them. Step 2 runs only
  when step 1 holds fewer than `limit + 1` rows. It reads the trigram matches in a
  `MATERIALIZED` CTE, then sorts them. Each step reads the full row for the page ids only.
  Reference: `apps/core-api/src/modules/admin/accounts/repository.rs`.
- Tests: a plan-shape test (`pagination::plan_nodes`, a generic plan with `enable_seqscan`
  off) names the sort and trigram indexes. An equivalence test compares the hybrid pages with a
  plain filtered and sorted read. A small `window` reaches both steps.

## D11 — Delete strategy and soft-delete lifecycle

A `deleted_at` column is cheap on day one. At hundreds of millions of rows, every index still
carries the deleted rows, and daily queries slow down. Soft delete without a lifecycle only
moves the cost to the future. Choose a strategy per table in the migration that creates it,
and write the choice in a SQL comment.

| Strategy | Use for | Delete operation |
|---|---|---|
| **Never delete** | Financial and legal records: invoices, payments, journal entries, quota movements | Domain action that changes status (`cancel`, `void`). No delete endpoint. |
| **Hard delete** (default) | Data with no restore need and no references | `DELETE`. The audit entry (S02) keeps the history. |
| **Soft delete** | Data users must restore, or master data that history still references (event_packages, customers) | `UPDATE ... SET deleted_at = now()` |

A soft-delete table MUST have all of the following:

1. **Partial indexes for active rows.** Every index that serves normal queries has
   `WHERE deleted_at IS NULL`. Unique constraints become partial unique indexes, so a deleted
   code does not block a new package with the same code.
   ```sql
   CREATE UNIQUE INDEX event_packages_code_active_uq ON event_packages (code) WHERE deleted_at IS NULL;
   CREATE INDEX event_packages_created_active_idx ON event_packages (id DESC) WHERE deleted_at IS NULL;
   CREATE INDEX event_packages_deleted_at_idx ON event_packages (deleted_at) WHERE deleted_at IS NOT NULL; -- for the retention job
   ```
   Every normal read in the repository includes `AND deleted_at IS NULL`, so the planner can
   use the partial index. Only explicit "trash" queries omit it.

2. **Archive table (cold storage).** `<table>_deleted` has the same columns plus
   `archived_at TIMESTAMPTZ NOT NULL DEFAULT now()`, no foreign keys, and only an index on
   `archived_at`. A retention job moves rows soft-deleted more than **N days** ago
   (default 30, per-table config) into it, in batches.

3. **Hard delete from the archive.** The same job deletes archive rows older than **M days**
   (default 365, per-table config). Data with a legal retention period sets M to that period.

Rules that keep this safe:
- A migration that changes a soft-delete table changes its `_deleted` table in the same
  migration. Column order must match, because the move uses `SELECT *`.
- The move skips rows that other tables still reference. Those rows stay soft-deleted in the
  main table, because history needs them.
- The job runs in batches (for example 1,000 rows per transaction) with `FOR UPDATE SKIP LOCKED`,
  so it never holds long locks.
- Restore works only before the move. After the move, restore is a manual, audited operation.

The full how-to (migration template, retention job, tests) is in
`../../../backend-database/references/soft-delete.md`.

## Concurrency and integrity (D12–D14)

A cross-row invariant ("at least one X", "no Y while Z") needs one shared lock that every writer takes (`pg_advisory_xact_lock` or the parent row), then the count, then the write. A row lock per target does not serialize two targets. Back it with a deferred constraint trigger that takes the same lock and also fires on `DELETE`.


A service check that reads, decides, and then writes is correct for one request at a time.
Two operators, a double click, or a retry run it twice at once, and both reads see the old
state. D12–D14 make the database the final judge. T07 proves each case with parallel calls.

## D12 — Conditional state transitions and optimistic locks

**Why.** Two staff members void the same paid invoice at the same moment. Both read
`status = 'paid'`, both write `void`, and both refunds go out. Or two operators edit one participant
record; the second save silently erases the first operator's accommodation note.

**Pattern.** One UPDATE that states the expected status. `rows_affected` decides the outcome.

```rust
// repository.rs
/// Returns false when the invoice is missing, in another Tenant, or no longer `paid`.
pub(super) async fn void_if_paid(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    id: Uuid,
    actor_id: Uuid,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        r#"UPDATE invoices
           SET status = 'void', voided_by = $3, voided_at = now(), updated_at = now()
           WHERE tenant_id = $1 AND id = $2 AND status = 'paid'"#,
        tenant_id,
        id,
        actor_id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

// service.rs
if !repository::void_if_paid(&mut *tx, actor.tenant_id(), id, actor.user_id()).await? {
    // Tell "missing" (404) apart from "wrong state" (409) with a read in the same transaction.
    let exists = repository::exists(&mut *tx, actor.tenant_id(), id).await?;
    return Err(if exists { InvoiceError::InvalidState(id) } else { InvoiceError::NotFound(id) });
}
```

Every edit of a stored record uses a `version` column, also when one person usually edits it: a second tab
is enough to lose a change. The screen side is `live-updates`.

```sql
ALTER TABLE participants ADD COLUMN version INTEGER NOT NULL DEFAULT 1;
```

```rust
// The client sends the version it read; the update bumps it.
let result = sqlx::query!(
    r#"UPDATE participants
       SET name = $4, accommodations = $5, version = version + 1, updated_at = now()
       WHERE tenant_id = $1 AND id = $2 AND version = $3"#,
    tenant_id,
    id,
    expected_version,
    data.name,
    data.accommodations,
)
.execute(db)
.await?;
// result.rows_affected() == 0 → missing (404) or stale (409), told apart as above.
```

- 0 rows and the row exists → `StaleVersion` → 409 `stale_version`. The client reloads.
- `InvalidState` → 409 `invalid_state` (`AppError::InvalidState`, `AppError::StaleVersion` exist in `error.rs`).
- The response DTO carries `version` so the next edit can send it.

**Test.** T07: 10 parallel voids of one invoice → exactly one `Ok`, nine `InvalidState`, one
audit row. Two edits with the same version → the second gets `StaleVersion`.

## D13 — Database constraints back every invariant

**Why.** The service checks "is invoice number INV-0042 free?" and two requests both see
"yes". Or it checks "does this participant already have an running exam attempt?" and two
starts pass. A service check alone loses every race. A constraint never does.

**Pattern.** Put the rule in the table, keep the service check for a friendly message, and
map the constraint violation to a business variant (E03).

```sql
-- Natural key per Tenant (S09).
ALTER TABLE invoices ADD CONSTRAINT invoices_tenant_number_uq UNIQUE (tenant_id, number);

-- "One open X per Y": a partial unique index.
CREATE UNIQUE INDEX exam_attempts_one_open_per_participant_uq
    ON exam_attempts (tenant_id, participant_id)
    WHERE ended_at IS NULL;

-- Ranges (S12).
ALTER TABLE invoices ADD CONSTRAINT invoices_discount_ck CHECK (discount >= 0 AND discount <= subtotal);
```

```rust
// Map by constraint name, so two unique constraints on one table give different variants.
.map_err(|err| match &err {
    sqlx::Error::Database(db) if db.constraint() == Some("exam_attempts_one_open_per_participant_uq") => {
        AttemptError::AlreadyRunning(participant_id)
    }
    _ => AttemptError::Db(err),
})?;
```

- Name every constraint and index explicitly. Generated names change between migrations.
- Add a `CHECK` for the shape of client text (length, lower case, key format). The column
  conventions and the normalization check are in `backend-database/references/schema-design.md`.
- A rule that needs data from another table (for example "refund ≤ payment") uses a
  conditional statement (D12) or a locked read (D14), plus a `CHECK` where the data is on
  one row.

**Test.** T07: 10 parallel starts of one participant → one `Ok`, nine `AlreadyRunning`. A
direct SQL insert that skips the service still fails on the constraint.

## D14 — Check-then-act in one transaction with locked rows

**Why.** Two operators take the last seat of an event. Both read `quota = 1`, both pass the
check, and quota goes to `-1`. Or the check runs in one transaction and the write in the
next, so another request changes the row in between.

**Pattern.** Prefer one conditional statement (D08, D12). When the decision needs several rows
or several tables, lock the rows first, in id order, in the same transaction.

```rust
// An order takes quota of several packages. Lock all quota rows in a fixed order, so two orders
// with the same packages never wait on each other in opposite order (deadlock).
let rows = sqlx::query!(
    r#"SELECT package_id, quantity
       FROM package_quotas
       WHERE tenant_id = $1 AND package_id = ANY($2)
       ORDER BY package_id
       FOR UPDATE"#,
    tenant_id,
    &package_ids[..],
)
.fetch_all(&mut *tx)
.await?;

// Decide in Rust with the locked values; then write in the same transaction (D09: one batch).
for line in &lines {
    let available = rows.iter().find(|r| r.package_id == line.package_id).map_or(0, |r| r.quantity);
    if available < line.quantity {
        return Err(OrderError::InsufficientQuota(line.package_id)); // tx rolls back, locks released
    }
}
repository::decrement_quotas(&mut *tx, tenant_id, &lines).await?; // one UPDATE ... FROM UNNEST
```

- Never pass a value read in one transaction into a write in another.
- Do not call external services while the rows are locked (D03).
- `FOR UPDATE` on a missing row locks nothing. Missing rows are an error, not "0 available"
  when the package must exist.
- A `CHECK (quantity >= 0)` on `package_quotas` backs the rule (D13).

**Test.** T07: quota 1, 10 parallel sales of 1 → one `Ok`, nine `InsufficientQuota`, final
quota 0, one quota movement row.

## D15 — A migration serves two releases

**Why.** During a deploy, the old API still runs while the migration is done. A dropped or renamed column
breaks every request of the old release. A rollback then has no table to return to.

Order: add the new column (nullable, or with a default) → write both → fill the old rows in batches →
read the new one → remove the old one in a later release. Steps: `backend-database` → Changing a table
that already has data. The review asks one question: does the previous release still work after this file?

Before the first production release, a migration may still change a table directly.

## D16 — Row level security

Decision and policy text: ADR 0019. A new Tenant table copies this block into its migration:

```sql
ALTER TABLE exams ENABLE ROW LEVEL SECURITY;
ALTER TABLE exams FORCE ROW LEVEL SECURITY;
CREATE POLICY exams_tenant ON exams
    USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
```

The `SELECT` around `current_setting` makes PostgreSQL compute the value once per query, not once per row. Every read and
write runs in `begin_tenant(&self.db, tenant_id)`. The Tenant comes from the session, never from the request (S09). T10 adds one
query without a filter and expects no row of the other Tenant. A fixture uses the owner pool, which a superuser runs: it
sees everything, so assert through the runtime pool (`test_support::runtime_role_pool`).

## D17 — Lock timeout

**Why.** `ALTER TABLE` waits for a running query, and every new query then waits behind the `ALTER`. One slow report
stops the whole API. With a limit, the migration fails after 5 seconds and the deploy tries again.

- First statement: `SET LOCAL lock_timeout = '5s';`. A concurrent index has no transaction: use `SET lock_timeout`.
- A `CHECK` or a foreign key on a large table: add it `NOT VALID` in one migration, `VALIDATE CONSTRAINT` in the next.
- `NOT NULL` on a large table: `ADD CONSTRAINT x_nn NOT NULL col NOT VALID`, fill the old rows, then `VALIDATE` (PostgreSQL 18). A plain
  `SET NOT NULL` reads the whole table under the lock.
- A new column with a constant default needs one step; PostgreSQL does not rewrite the table.
- Fill old rows in the worker, 1 000 rows per transaction, never in the migration.
- A failed `CREATE INDEX CONCURRENTLY` leaves an invalid index: check `pg_index.indisvalid`, drop it, and try again.
