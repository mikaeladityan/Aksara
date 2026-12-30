# Schedules — Cron Jobs in the Worker (J09)

All timetable work runs as `apalis-cron` workers registered in `crates/platform/src/schedules.rs`.
Only the instance with `WORKER_RUN_SCHEDULES=true` registers them.

| Schedule | Cron (sec min hour day month weekday) | Work |
|---|---|---|
| `outbox.relay` | `*/5 * * * * *` | Push pending outbox rows to Redis; purge sent rows > 7 days (`outbox.md`) |
| `retention.soft_delete` | `0 30 2 * * *` | Archive and purge soft-deleted rows per `RetentionPolicy` (D11) |
| `queues.vacuum` | `0 0 3 * * *` | Remove finished job data from Redis |

## `crates/platform/src/schedules.rs`

```rust
//! Timetable jobs. Registered only when `WORKER_RUN_SCHEDULES=true` (J09).

use std::str::FromStr;

use apalis::prelude::{BoxDynError, Data, Monitor, WorkerBuilder, WorkerBuilderExt};
use apalis_cron::{CronScheduler, Tick};
use jiff_cron::{Schedule as JiffSchedule, jiff::tz::TimeZone};
use redis::aio::ConnectionManager;

use crate::state::AppState;

pub(crate) fn register(
    monitor: Monitor,
    state: &AppState,
    _redis: &ConnectionManager,
) -> anyhow::Result<Monitor> {
    let retention = JiffSchedule::from_str("0 30 2 * * *")?;
    let db = state.db.clone();

    Ok(monitor.register(move |_restarts| {
        WorkerBuilder::new("retention.soft_delete")
            .backend(CronScheduler::new(retention.clone()).with_timezone(TimeZone::UTC))
            .data(db.clone())
            .enable_tracing()
            .build(run_retention)
    }))
    // Register `outbox.relay` and `queues.vacuum` the same way.
}

/// Archives and purges soft-deleted rows for every registered policy (D11).
async fn run_retention(_tick: Tick<TimeZone>, db: Data<sqlx::PgPool>) -> Result<(), BoxDynError> {
    platform::retention::run_all(&db).await?;
    Ok(())
}
```

Rules for scheduled handlers:
- Idempotent (J03): a restart near the tick can repeat it.
- Batched: each run processes bounded batches and stops when a batch is empty or a time
  budget is used up, so one run never overlaps the next for long.
- One summary log line per run: counts and duration.
- Times are UTC unless a schedule is explicitly business-time (`.with_timezone(..)`); write
  which in the table above.

The retention logic itself is described in
`../../backend-database/references/soft-delete.md` (`RetentionPolicy`, archive and purge SQL).
