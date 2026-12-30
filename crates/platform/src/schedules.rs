//! Timetable jobs of the platform tables. Registered only when `WORKER_RUN_SCHEDULES=true` (J09).

use std::{str::FromStr, sync::Arc};

use apalis::prelude::{BoxDynError, Data, Monitor, WorkerBuilder, WorkerBuilderExt};
use apalis_cron::{CronScheduler, Tick};
use jiff_cron::{Schedule as JiffSchedule, jiff::tz::TimeZone};
use sqlx::PgPool;

use crate::{
    outbox::{self, Dispatch},
    retention::RetentionPolicy,
};

/// Every 5 seconds, UTC.
const RELAY_SCHEDULE: &str = "*/5 * * * * *";
/// Daily at 02:30:00 UTC.
const RETENTION_SCHEDULE: &str = "0 30 2 * * *";
/// Daily at 02:45:00 UTC.
const AUDIT_SCHEDULE: &str = "0 45 2 * * *";
/// Hourly at minute 15, UTC.
const IDEMPOTENCY_SCHEDULE: &str = "0 15 * * * *";

/// The soft-delete tables of an app: one entry per module that owns one.
pub type Policies = &'static [&'static RetentionPolicy];

/// Registers the outbox relay, the retention of soft-deleted and audit rows, and the idempotency purge. `dispatch` is
/// the one dispatcher of the app.
pub fn register<D: Dispatch + 'static>(
    monitor: Monitor,
    db: &PgPool,
    dispatch: Arc<D>,
    policies: Policies,
) -> anyhow::Result<Monitor> {
    let relay = JiffSchedule::from_str(RELAY_SCHEDULE)?;
    let relay_db = db.clone();
    let retention = JiffSchedule::from_str(RETENTION_SCHEDULE)?;
    let retention_db = db.clone();
    let idempotency = JiffSchedule::from_str(IDEMPOTENCY_SCHEDULE)?;
    let idempotency_db = db.clone();
    let audit = JiffSchedule::from_str(AUDIT_SCHEDULE)?;
    let audit_db = db.clone();

    Ok(monitor
        .register(move |_restarts| {
            WorkerBuilder::new("outbox.relay")
                .backend(CronScheduler::new(relay.clone()).with_timezone(TimeZone::UTC))
                .data(relay_db.clone())
                .data(dispatch.clone())
                .enable_tracing()
                .build(run_outbox_relay::<D>)
        })
        .register(move |_restarts| {
            WorkerBuilder::new("retention.soft_delete")
                .backend(CronScheduler::new(retention.clone()).with_timezone(TimeZone::UTC))
                .data(retention_db.clone())
                .data(policies)
                .enable_tracing()
                .build(run_retention)
        })
        .register(move |_restarts| {
            WorkerBuilder::new("retention.idempotency_keys")
                .backend(CronScheduler::new(idempotency.clone()).with_timezone(TimeZone::UTC))
                .data(idempotency_db.clone())
                .enable_tracing()
                .build(run_idempotency_purge)
        })
        .register(move |_restarts| {
            WorkerBuilder::new("retention.audit_logs")
                .backend(CronScheduler::new(audit.clone()).with_timezone(TimeZone::UTC))
                .data(audit_db.clone())
                .enable_tracing()
                .build(run_audit_purge)
        }))
}

/// Every 5 s: pushes due outbox rows to their queues and purges sent rows older than 7 days (J02).
async fn run_outbox_relay<D: Dispatch + 'static>(
    _tick: Tick<TimeZone>,
    db: Data<PgPool>,
    dispatch: Data<Arc<D>>,
) -> Result<(), BoxDynError> {
    let started = std::time::Instant::now();
    let report = outbox::relay_once(&db, &**dispatch, outbox::PUSH_TIMEOUT).await?;
    if report.sent + report.failed > 0 {
        tracing::info!(sent = report.sent, failed = report.failed, elapsed = ?started.elapsed(), "outbox relayed");
    }
    Ok(())
}

/// Archives and purges soft-deleted rows for every registered policy (D11).
async fn run_retention(
    _tick: Tick<TimeZone>,
    db: Data<PgPool>,
    policies: Data<Policies>,
) -> Result<(), BoxDynError> {
    crate::retention::run_all(&db, &policies).await?;
    Ok(())
}

/// Daily: deletes audit rows older than two years (D11).
async fn run_audit_purge(_tick: Tick<TimeZone>, db: Data<PgPool>) -> Result<(), BoxDynError> {
    let started = std::time::Instant::now();
    let purged = crate::audit::purge_expired(&db).await?;
    tracing::info!(purged, elapsed = ?started.elapsed(), "audit rows purged");
    Ok(())
}

/// Hourly: deletes `Idempotency-Key` rows older than 24 h (S11). UTC, not business time.
async fn run_idempotency_purge(_tick: Tick<TimeZone>, db: Data<PgPool>) -> Result<(), BoxDynError> {
    let started = std::time::Instant::now();
    let purged = crate::idempotency::purge_expired(&db).await?;
    tracing::info!(purged, elapsed = ?started.elapsed(), "idempotency keys purged");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        str::FromStr,
        sync::{Arc, Mutex},
    };

    use apalis::prelude::Data;
    use apalis_cron::Tick;
    use jiff_cron::{
        Schedule as JiffSchedule,
        jiff::{Timestamp, tz::TimeZone},
    };
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::{
        IDEMPOTENCY_SCHEDULE, RELAY_SCHEDULE, RETENTION_SCHEDULE, run_idempotency_purge,
        run_outbox_relay,
    };
    use crate::{
        outbox::{self, Dispatch, DispatchError},
        test_support::runtime_role_pool,
    };

    /// 2026-11-23T02:29:58Z.
    const FIXED_INSTANT: i64 = 1_795_400_998;

    /// The only crate-specific code of the tick tests: the next `n` UNIX-second ticks after an instant.
    fn next_ticks(expr: &str, after_unix: i64, n: usize) -> Vec<i64> {
        let schedule = JiffSchedule::from_str(expr).unwrap();
        let after = Timestamp::from_second(after_unix)
            .unwrap()
            .to_zoned(TimeZone::UTC);
        schedule
            .after(after)
            .take(n)
            .map(|t| t.timestamp().as_second())
            .collect()
    }

    #[test]
    fn relay_schedule_ticks_every_5_seconds() {
        assert_eq!(
            next_ticks(RELAY_SCHEDULE, FIXED_INSTANT, 3),
            [
                1_795_401_000, // 2026-11-23T02:30:00Z
                1_795_401_005, // 2026-11-23T02:30:05Z
                1_795_401_010, // 2026-11-23T02:30:10Z
            ]
        );
    }

    #[test]
    fn retention_schedule_ticks_daily_at_0230() {
        assert_eq!(
            next_ticks(RETENTION_SCHEDULE, FIXED_INSTANT, 3),
            [
                1_795_401_000, // 2026-11-23T02:30:00Z
                1_795_487_400, // 2026-11-24T02:30:00Z
                1_795_573_800, // 2026-11-25T02:30:00Z
            ]
        );
    }

    #[test]
    fn audit_schedule_ticks_daily_at_0245() {
        assert_eq!(
            next_ticks(super::AUDIT_SCHEDULE, FIXED_INSTANT, 2),
            [
                1_795_401_900, // 2026-11-23T02:45:00Z
                1_795_488_300, // 2026-11-24T02:45:00Z
            ]
        );
    }

    #[test]
    fn idempotency_schedule_ticks_hourly_at_minute_15() {
        assert_eq!(
            next_ticks(IDEMPOTENCY_SCHEDULE, FIXED_INSTANT, 3),
            [
                1_795_403_700, // 2026-11-23T03:15:00Z
                1_795_407_300, // 2026-11-23T04:15:00Z
                1_795_410_900, // 2026-11-23T05:15:00Z
            ]
        );
    }

    #[derive(Default)]
    struct Recorder(Mutex<Vec<Uuid>>);

    impl Dispatch for Recorder {
        async fn push(
            &self,
            _queue: &str,
            key: Uuid,
            _payload: serde_json::Value,
        ) -> Result<(), DispatchError> {
            self.0.lock().unwrap().push(key);
            Ok(())
        }
    }

    /// The cron handler itself relays, so the schedule is wired to the relay (J02).
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn outbox_relay_tick_pushes_pending_rows(pool: PgPool) {
        outbox::enqueue(
            &runtime_role_pool(&pool),
            "tests.job",
            &serde_json::json!({}),
        )
        .await
        .unwrap();
        let recorder = Arc::new(Recorder::default());

        run_outbox_relay(
            Tick::<TimeZone>::new(0),
            Data::new(runtime_role_pool(&pool)),
            Data::new(recorder.clone()),
        )
        .await
        .unwrap();

        let id: Uuid = sqlx::query_scalar("SELECT id FROM outbox_jobs WHERE sent_at IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(*recorder.0.lock().unwrap(), [id]);
    }

    /// The cron handler itself purges, so the schedule is wired to the right function.
    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn idempotency_purge_tick_deletes_expired_keys(pool: PgPool) {
        for age in ["25 hours", "1 hour"] {
            sqlx::query(
                "INSERT INTO idempotency_keys (actor_id, key, request_hash, created_at)
                 VALUES ($1, $2, $3, now() - $4::interval)",
            )
            .bind(Uuid::now_v7())
            .bind(Uuid::now_v7())
            .bind(vec![0_u8; 32])
            .bind(age)
            .execute(&pool)
            .await
            .unwrap();
        }

        run_idempotency_purge(
            Tick::<TimeZone>::new(0),
            Data::new(runtime_role_pool(&pool)),
        )
        .await
        .unwrap();

        let left: i64 = sqlx::query_scalar("SELECT count(*) FROM idempotency_keys")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(left, 1);
    }
}
