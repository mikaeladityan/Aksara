# Soft Delete Lifecycle — Partial Indexes, Archive, Purge (D11)

Soft delete is not the default. Use it only when users must restore data, or when history
still references the row (event_packages, customers). Financial and legal records are never
deleted; they change status (`cancel`, `void`). Everything else uses hard delete with the
audit log as history.

## Lifecycle

```
active (deleted_at IS NULL)
  │  DELETE endpoint → UPDATE SET deleted_at = now()
  ▼
soft-deleted (deleted_at IS NOT NULL)   ← restore possible
  │  retention job, after ARCHIVE_AFTER_DAYS (default 30)
  ▼
archived (row in <table>_deleted)       ← restore = manual, audited operation
  │  retention job, after PURGE_AFTER_DAYS (default 365, or the legal retention period)
  ▼
gone
```

## 1. Schema

Template with all indexes: `../../backend-module/templates/01-migration-model.md`. Checklist:

- [ ] `deleted_at TIMESTAMPTZ` (nullable).
- [ ] Every normal index and every unique constraint is partial: `WHERE deleted_at IS NULL`.
      A full unique index would block re-using a deleted code or email.
- [ ] `<table>_deleted_at_idx ON <table> (deleted_at) WHERE deleted_at IS NOT NULL` for the job.
- [ ] `<table>_deleted` with the same columns **in the same order**, plus
      `archived_at TIMESTAMPTZ NOT NULL DEFAULT now()`, no foreign keys, index on `archived_at`.

## 2. Repository reads

Every normal query includes `AND deleted_at IS NULL`. Without it, the planner cannot use the
partial indexes, and deleted rows leak into results. Only explicit "trash" endpoints omit it.

## 3. Restore (optional, before archive)

```sql
UPDATE event_packages SET deleted_at = NULL, updated_at = now()
WHERE id = $1 AND deleted_at IS NOT NULL
```

Map a unique violation to a business error: another active row may now own the code.
Audit with action `<module>.restore`.

## 4. Retention job — schedule `retention.soft_delete` in the worker

Runs daily as an `apalis-cron` schedule in `bin/worker.rs`, on the one instance with
`WORKER_RUN_SCHEDULES=true` (see `../../backend-jobs/references/schedules.md`). It runs
beside the API, so a failure never affects requests.

Each soft-delete table registers one `RetentionPolicy`:

```rust
// crates/platform/src/retention.rs
pub struct RetentionPolicy {
    pub table: &'static str,           // "event_packages"
    pub archive_after_days: i32,       // move to <table>_deleted after this many days
    pub purge_after_days: i32,         // delete from <table>_deleted after this many days
    /// Extra SQL predicate that excludes rows still referenced by other tables.
    /// Written by the owning module, for example:
    /// "NOT EXISTS (SELECT 1 FROM order_lines l WHERE l.package_id = t.id)"
    pub still_referenced_guard: Option<&'static str>,
}
```

Each module that owns a soft-delete table exposes its policy (for example
`event_packages::RETENTION`), and `platform::retention::run_all` iterates over the list. All strings are
`&'static str` from code, never user input, so building this SQL is allowed with
`AssertSqlSafe` and a comment (D04).

```rust
// crates/platform/src/retention.rs (continued)
use sqlx::{AssertSqlSafe, PgPool};

const BATCH_SIZE: i64 = 1_000;

/// One entry per module that owns a soft-delete table, alphabetical.
const POLICIES: &[&RetentionPolicy] = &[
    // &crate::modules::event_packages::RETENTION,
];

/// Archives, then purges, every registered table in batches. Safe to repeat (J03).
pub(crate) async fn run_all(db: &PgPool) -> anyhow::Result<()> {
    for policy in POLICIES {
        let started = std::time::Instant::now();
        let archived = archive(db, policy).await?;
        let purged = purge(db, policy).await?;
        tracing::info!(table = policy.table, archived, purged, elapsed = ?started.elapsed(), "retention run");
    }
    Ok(())
}

async fn archive(db: &PgPool, policy: &RetentionPolicy) -> anyhow::Result<u64> {
    let t = policy.table;
    let guard = policy.still_referenced_guard.map(|g| format!("AND {g}")).unwrap_or_default();
    // Table name and guard are code-defined constants, never user input (D04).
    let sql = format!(
        "WITH moved AS (DELETE FROM {t} t WHERE t.id IN (SELECT id FROM {t} t \
         WHERE t.deleted_at < now() - make_interval(days => $1) {guard} \
         ORDER BY t.deleted_at LIMIT $2 FOR UPDATE SKIP LOCKED) RETURNING t.*) \
         INSERT INTO {t}_deleted SELECT moved.*, now() FROM moved"
    );
    run_batches(db, &sql, policy.archive_after_days).await
}

async fn purge(db: &PgPool, policy: &RetentionPolicy) -> anyhow::Result<u64> {
    let t = policy.table;
    // Table name is a code-defined constant, never user input (D04).
    let sql = format!(
        "DELETE FROM {t}_deleted WHERE id IN (SELECT id FROM {t}_deleted \
         WHERE archived_at < now() - make_interval(days => $1) ORDER BY archived_at LIMIT $2)"
    );
    run_batches(db, &sql, policy.purge_after_days).await
}

/// Each statement is its own transaction, so no lock is held for long.
async fn run_batches(db: &PgPool, sql: &str, days: i32) -> anyhow::Result<u64> {
    let mut total = 0;
    loop {
        let rows = sqlx::query(AssertSqlSafe(sql.to_owned()))
            .bind(days)
            .bind(BATCH_SIZE)
            .execute(db)
            .await?
            .rows_affected();
        if rows == 0 {
            return Ok(total);
        }
        total += rows;
    }
}
```

The SQL for `event_packages` reads as follows.

Archive one batch (repeat until it moves 0 rows):

```sql
WITH moved AS (
    DELETE FROM event_packages t
    WHERE t.id IN (
        SELECT id FROM event_packages t
        WHERE t.deleted_at < now() - make_interval(days => $1)
          AND NOT EXISTS (SELECT 1 FROM order_lines l WHERE l.package_id = t.id) -- guard
        ORDER BY t.deleted_at
        LIMIT $2
        FOR UPDATE SKIP LOCKED
    )
    RETURNING t.*
)
INSERT INTO event_packages_deleted
SELECT moved.*, now() FROM moved
```

Purge one batch from the archive (repeat until it deletes 0 rows):

```sql
DELETE FROM event_packages_deleted
WHERE id IN (
    SELECT id FROM event_packages_deleted
    WHERE archived_at < now() - make_interval(days => $1)
    ORDER BY archived_at
    LIMIT $2
)
```

Job rules:
- Batch size about 1,000 rows, one transaction per batch, so no lock is held for long.
- `FOR UPDATE SKIP LOCKED` lets the job skip rows that a request is changing.
- Rows still referenced (guard) stay soft-deleted in the main table. History needs them.
- Log one summary line per table: archived count, purged count, duration.
- Return an error on failure, so the run is logged as failed and retried on the next tick.

## 5. Tests

- Soft-deleted rows are not returned by get/list.
- A deleted unique value can be reused.
- Retention: insert a row, set `deleted_at = now() - interval '31 days'`, run the archive
  step, assert the row moved to `<table>_deleted`.
- Guard: a referenced soft-deleted row is not moved.
- Purge: set `archived_at` older than the purge window, run purge, assert the row is gone.

## When soft delete is not enough

Tables that reach hundreds of millions of rows even with archiving (event logs, audit logs)
need **range partitioning by time** (monthly partitions). Dropping an old partition is
instant and leaves no index bloat. Plan this before the table is large; converting later
needs a data migration.
