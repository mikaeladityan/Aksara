# Transactional Outbox (J02)

The outbox makes "change data + schedule a job" atomic: both commit together or neither does.

## Migration

```sql
-- up
-- Delete strategy: hard delete; sent rows are purged after 7 days by the outbox schedule.
CREATE TABLE outbox_jobs (
    id          UUID PRIMARY KEY,
    queue       TEXT NOT NULL,                 -- "<module>.<job>" (J07)
    payload     JSONB NOT NULL,                -- ids only (J04)
    run_after   TIMESTAMPTZ NOT NULL DEFAULT now(),
    attempts    INT NOT NULL DEFAULT 0,
    last_error  TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    sent_at     TIMESTAMPTZ
);
CREATE INDEX outbox_jobs_pending_idx ON outbox_jobs (run_after) WHERE sent_at IS NULL;
CREATE INDEX outbox_jobs_sent_idx ON outbox_jobs (sent_at) WHERE sent_at IS NOT NULL;
```

```sql
-- down
DROP TABLE outbox_jobs;
```

## `crates/platform/src/outbox.rs` — write side

```rust
use serde::Serialize;
use sqlx::PgExecutor;
use uuid::Uuid;

/// Records a job in the caller's transaction. The relay pushes it to Redis after commit.
pub async fn enqueue<T: Serialize>(
    db: impl PgExecutor<'_>,
    queue: &str,
    payload: &T,
) -> sqlx::Result<()> {
    let payload = serde_json::to_value(payload).map_err(|err| sqlx::Error::Encode(Box::new(err)))?;
    sqlx::query!(
        "INSERT INTO outbox_jobs (id, queue, payload) VALUES ($1, $2, $3)",
        Uuid::now_v7(),
        queue,
        payload,
    )
    .execute(db)
    .await?;
    Ok(())
}
```

Use in a service, inside the transaction that makes the change:

```rust
let mut tx = self.db.begin().await?;
let invoice = repository::issue(&mut *tx, id).await?;
audit::record(&mut *tx, AuditEntry::new(actor, "invoices.issue", id)).await?;
outbox::enqueue(&mut *tx, jobs::SEND_EMAIL, &SendInvoiceEmail { invoice_id: id }).await?;
tx.commit().await?;
```

## Relay — read side (a schedule in the worker)

Runs every few seconds on the scheduler instance (`schedules.md`). Per batch:

```sql
SELECT id, queue, payload
FROM outbox_jobs
WHERE sent_at IS NULL AND run_after <= now()
ORDER BY run_after
LIMIT 100
FOR UPDATE SKIP LOCKED
```

For each row, inside the same transaction:
1. Push to the queue named in `queue` with **idempotency key = outbox id** (the queue sets an
   idempotency TTL; without one the key is deleted at once), so a relay crash
   after the push but before `sent_at` does not create a second job (J03).
2. `UPDATE outbox_jobs SET sent_at = now() WHERE id = $1`.
3. On push failure: `attempts = attempts + 1, last_error = $2, run_after = now() + backoff`,
   and continue with the next row. Alert when `attempts` passes a threshold.

The relay maps `queue` → a typed `JobQueue<T>` through a `match` on the queue constants, so
an unknown queue name is a logged error, not a panic (G01).

Purge: the same schedule deletes rows with `sent_at < now() - interval '7 days'` in batches.

## Why not push to Redis right after `commit()`?

A crash, deploy, or Redis outage between `commit()` and the push loses the job, and nothing
records that it was ever needed. With the outbox, the row waits in Postgres until the relay
succeeds.
