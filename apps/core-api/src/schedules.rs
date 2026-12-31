//! The timetable of this app (J09): the platform schedules plus one worker per module schedule.

use std::{str::FromStr, sync::Arc};

use apalis::prelude::{BoxDynError, Data, Monitor, WorkerBuilder, WorkerBuilderExt};
use apalis_cron::{CronScheduler, Tick};
use jiff_cron::{Schedule as JiffSchedule, jiff::tz::TimeZone};
use platform::{
    outbox::Dispatch,
    schedules::{self, Policies},
};

use crate::{
    modules::{
        admin::auth::AdminAuthService,
        portal::{auth::PortalAuthService, tenants::PortalTenantsService},
    },
    state::AppState,
};

/// Daily at 02:45:00 UTC.
const ADMIN_SESSIONS_SCHEDULE: &str = "0 45 2 * * *";
/// Daily at 02:50:00 UTC.
const PORTAL_AUTH_SCHEDULE: &str = "0 50 2 * * *";
/// Daily at 02:55:00 UTC.
const PORTAL_TENANTS_SCHEDULE: &str = "0 55 2 * * *";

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
    let portal_auth_at = JiffSchedule::from_str(PORTAL_AUTH_SCHEDULE)?;
    let portal_auth = state.portal_auth.clone();
    let portal_tenants_at = JiffSchedule::from_str(PORTAL_TENANTS_SCHEDULE)?;
    let portal_tenants = state.portal_tenants.clone();

    Ok(monitor
        .register(move |_restarts| {
            WorkerBuilder::new("retention.admin_sessions")
                .backend(CronScheduler::new(admin_sessions.clone()).with_timezone(TimeZone::UTC))
                .data(admin_auth.clone())
                .enable_tracing()
                .build(run_admin_session_purge)
        })
        .register(move |_restarts| {
            WorkerBuilder::new("retention.portal_auth")
                .backend(CronScheduler::new(portal_auth_at.clone()).with_timezone(TimeZone::UTC))
                .data(portal_auth.clone())
                .enable_tracing()
                .build(run_portal_auth_purge)
        })
        .register(move |_restarts| {
            WorkerBuilder::new("retention.portal_tenants")
                .backend(CronScheduler::new(portal_tenants_at.clone()).with_timezone(TimeZone::UTC))
                .data(portal_tenants.clone())
                .enable_tracing()
                .build(run_portal_tenants_purge)
        }))
}

/// Daily: deletes the dead rows of the Portal sign-in (D11, BR24).
async fn run_portal_auth_purge(
    _tick: Tick<TimeZone>,
    service: Data<PortalAuthService>,
) -> Result<(), BoxDynError> {
    let started = std::time::Instant::now();
    let purged = service.purge_expired().await?;
    tracing::info!(purged, elapsed = ?started.elapsed(), "portal sign-in rows purged");
    Ok(())
}

/// Daily: ends and deletes the old invitations, and deletes each Lembaga closed for too long (BR21).
async fn run_portal_tenants_purge(
    _tick: Tick<TimeZone>,
    service: Data<PortalTenantsService>,
) -> Result<(), BoxDynError> {
    let started = std::time::Instant::now();
    let purged = service.purge_expired().await?;
    tracing::info!(purged, elapsed = ?started.elapsed(), "lembaga rows purged");
    Ok(())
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
    use std::{str::FromStr, sync::Arc, time::Duration};

    use apalis::prelude::Data;
    use apalis_cron::Tick;
    use jiff_cron::{
        Schedule as JiffSchedule,
        jiff::{Timestamp, tz::TimeZone},
    };
    use platform::{
        auth::TokenCodec, rate_limit::fakes::FakeStore, test_support::runtime_role_pool,
    };
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::{
        ADMIN_SESSIONS_SCHEDULE, PORTAL_AUTH_SCHEDULE, PORTAL_TENANTS_SCHEDULE,
        run_admin_session_purge, run_portal_auth_purge, run_portal_tenants_purge,
    };
    use crate::{
        config::Config,
        modules::{
            admin::auth::test_support::{age_session, seed_account, seed_session, service},
            portal::{auth::PortalAuthService, tenants::PortalTenantsService},
        },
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

    fn portal_service(pool: &PgPool) -> PortalAuthService {
        let db = runtime_role_pool(pool);
        let tokens = TokenCodec::new(&Config::for_tests().token_key).unwrap();
        let limiter = Arc::new(FakeStore::default());
        PortalAuthService::new(db, limiter, tokens, Duration::ZERO, None)
    }

    async fn exec(pool: &PgPool, sql: &'static str) {
        sqlx::query(sql).execute(pool).await.unwrap();
    }

    async fn left(pool: &PgPool, sql: &'static str) -> Vec<String> {
        sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
    }

    #[test]
    fn portal_auth_schedule_ticks_daily_at_0250() {
        assert_eq!(
            next_ticks(PORTAL_AUTH_SCHEDULE, FIXED_INSTANT, 2),
            [1_795_402_200, 1_795_488_600]
        );
    }

    /// AC22, BR24, D11: each table keeps the row just inside its limit and drops the row just
    /// outside it.
    #[sqlx::test]
    async fn portal_auth_purge_tick_deletes_only_the_rows_past_their_limit(pool: PgPool) {
        exec(
            &pool,
            "INSERT INTO portal_registrations (id, email, name, requested_at, expires_at)
             SELECT uuidv7(), label, 'x', now() - age, now() - age + interval '24 hours'
               FROM (VALUES ('old@x.test', interval '7 days 1 minute'),
                            ('kept@x.test', interval '6 days 23 hours')) AS t(label, age)",
        )
        .await;
        exec(
            &pool,
            "INSERT INTO portal_accounts (id, email, name)
             SELECT uuidv7(), label, 'x' FROM (VALUES ('ended@x.test'), ('live@x.test')) AS t(label)",
        )
        .await;
        exec(
            &pool,
            "INSERT INTO portal_password_resets (account_id, id, requested_at, expires_at)
             SELECT id, uuidv7(), now() - interval '1 hour',
                    CASE email WHEN 'ended@x.test' THEN now() - interval '1 second'
                               ELSE now() + interval '1 minute' END
               FROM portal_accounts",
        )
        .await;
        exec(
            &pool,
            "INSERT INTO portal_mail_requests (kind, email_hash, last_sent_at, sent_count)
             VALUES ('registration', decode(repeat('00', 32), 'hex'),
                     now() - interval '1 day 1 minute', 1),
                    ('password_reset', decode(repeat('00', 32), 'hex'),
                     now() - interval '23 hours', 1)",
        )
        .await;
        exec(
            &pool,
            "INSERT INTO mail_deliveries (mail_id, claimed_at)
             VALUES ('00000000-0000-7000-8000-000000000001', now() - interval '30 days 1 minute'),
                    ('00000000-0000-7000-8000-000000000002', now() - interval '29 days')",
        )
        .await;
        exec(
            &pool,
            "INSERT INTO portal_sessions
                    (id, account_id, user_agent, created_at, last_seen_at, expires_at, revoked_at)
             SELECT uuidv7(), a.id, t.label, now() - interval '60 days', now() - interval '60 days',
                    now() + t.expires, now() + t.revoked
               FROM portal_accounts a,
                    (VALUES ('expired-old', interval '-31 days', NULL::interval),
                            ('revoked-old', interval '1 day', interval '-31 days'),
                            ('expired-recent', interval '-29 days', NULL),
                            ('revoked-recent', interval '1 day', interval '-29 days'),
                            ('live', interval '1 day', NULL)) AS t(label, expires, revoked)
              WHERE a.email = 'live@x.test'",
        )
        .await;

        run_portal_auth_purge(Tick::<TimeZone>::new(0), Data::new(portal_service(&pool)))
            .await
            .unwrap();

        assert_eq!(
            left(&pool, "SELECT email FROM portal_registrations").await,
            ["kept@x.test"]
        );
        let resets = "SELECT a.email FROM portal_password_resets r
                        JOIN portal_accounts a ON a.id = r.account_id";
        assert_eq!(left(&pool, resets).await, ["live@x.test"]);
        assert_eq!(
            left(&pool, "SELECT kind FROM portal_mail_requests").await,
            ["password_reset"]
        );
        assert_eq!(
            left(&pool, "SELECT mail_id::text FROM mail_deliveries").await,
            ["00000000-0000-7000-8000-000000000002"]
        );
        let sessions = "SELECT user_agent FROM portal_sessions ORDER BY user_agent";
        assert_eq!(
            left(&pool, sessions).await,
            ["expired-recent", "live", "revoked-recent"]
        );
        let accounts = "SELECT email FROM portal_accounts ORDER BY email";
        assert_eq!(left(&pool, accounts).await, ["ended@x.test", "live@x.test"]);
    }

    #[test]
    fn portal_tenants_schedule_ticks_daily_at_0255() {
        assert_eq!(
            next_ticks(PORTAL_TENANTS_SCHEDULE, FIXED_INSTANT, 2),
            [1_795_402_500, 1_795_488_900]
        );
    }

    /// The cron handler itself deletes, so the schedule is wired to the right function (AC16, BR21).
    #[sqlx::test]
    async fn portal_tenants_purge_tick_deletes_a_lembaga_closed_for_more_than_30_days(
        pool: PgPool,
    ) {
        exec(
            &pool,
            "INSERT INTO tenants (id, name, kind, city_code, closed_at)
             VALUES (uuidv7(), 'Old Lembaga', 'course', '35.78', now() - interval '31 days'),
                    (uuidv7(), 'Recent Lembaga', 'course', '35.78', now() - interval '29 days')",
        )
        .await;
        let db = runtime_role_pool(&pool);
        let service = PortalTenantsService::new(db, portal_service(&pool));

        run_portal_tenants_purge(Tick::<TimeZone>::new(0), Data::new(service))
            .await
            .unwrap();

        assert_eq!(
            left(&pool, "SELECT name FROM tenants").await,
            ["Recent Lembaga"]
        );
    }
}
