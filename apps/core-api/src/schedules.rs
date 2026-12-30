//! The timetable of this app (J09): the platform schedules plus one worker per module schedule.

use std::{str::FromStr, sync::Arc};

use apalis::prelude::{BoxDynError, Data, Monitor, WorkerBuilder, WorkerBuilderExt};
use apalis_cron::{CronScheduler, Tick};
use jiff_cron::{Schedule as JiffSchedule, jiff::tz::TimeZone};
use platform::{
    outbox::Dispatch,
    schedules::{self, Policies},
};

use crate::{modules::admin::auth::AdminAuthService, state::AppState};

/// Daily at 02:45:00 UTC.
const ADMIN_SESSIONS_SCHEDULE: &str = "0 45 2 * * *";

/// The soft-delete tables, one entry per module that owns one, alphabetical (D11).
const POLICIES: Policies = &[];

pub(crate) fn register<D: Dispatch + 'static>(
    monitor: Monitor,
    state: &AppState,
    dispatch: Arc<D>,
) -> anyhow::Result<Monitor> {
    let monitor = schedules::register(monitor, &state.db, dispatch, POLICIES)?;
    let admin_sessions = JiffSchedule::from_str(ADMIN_SESSIONS_SCHEDULE)?;
    let admin_auth = state.admin_auth.clone();

    Ok(monitor.register(move |_restarts| {
        WorkerBuilder::new("retention.admin_sessions")
            .backend(CronScheduler::new(admin_sessions.clone()).with_timezone(TimeZone::UTC))
            .data(admin_auth.clone())
            .enable_tracing()
            .build(run_admin_session_purge)
    }))
}

/// Daily: deletes admin sessions that ended more than 30 days ago (D11). UTC, not business time.
async fn run_admin_session_purge(
    _tick: Tick<TimeZone>,
    service: Data<AdminAuthService>,
) -> Result<(), BoxDynError> {
    let started = std::time::Instant::now();
    let purged = service.purge_expired_sessions().await?;
    tracing::info!(purged, elapsed = ?started.elapsed(), "admin sessions purged");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use apalis::prelude::Data;
    use apalis_cron::Tick;
    use jiff_cron::{
        Schedule as JiffSchedule,
        jiff::{Timestamp, tz::TimeZone},
    };
    use platform::test_support::runtime_role_pool;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::{ADMIN_SESSIONS_SCHEDULE, run_admin_session_purge};
    use crate::modules::admin::auth::test_support::{
        age_session, seed_account, seed_session, service,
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
    fn admin_sessions_schedule_ticks_daily_at_0245() {
        assert_eq!(
            next_ticks(ADMIN_SESSIONS_SCHEDULE, FIXED_INSTANT, 3),
            [
                1_795_401_900, // 2026-11-23T02:45:00Z
                1_795_488_300, // 2026-11-24T02:45:00Z
                1_795_574_700, // 2026-11-25T02:45:00Z
            ]
        );
    }

    /// The cron handler itself purges, so the schedule is wired to the right function (D11).
    /// ADR 0010 AC7 (issue #54): a session that ended 31 days ago goes; one that ended 29 days
    /// ago and a live one stay.
    #[sqlx::test]
    async fn admin_session_purge_tick_deletes_sessions_older_than_30_days(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let old = seed_session(&pool, seed.account_id).await;
        let recent = seed_session(&pool, seed.account_id).await;
        let live = seed_session(&pool, seed.account_id).await;
        age_session(&pool, old, "40 days", "40 days", "-31 days").await;
        age_session(&pool, recent, "40 days", "40 days", "-29 days").await;

        run_admin_session_purge(
            Tick::<TimeZone>::new(0),
            Data::new(service(&runtime_role_pool(&pool))),
        )
        .await
        .unwrap();

        let left: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM admin_sessions ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert_eq!(left, [recent, live]);
    }
}
