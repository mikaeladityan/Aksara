//! The daily cleanup of the Lembaga tables (AC16, AB16, BR12, BR21).

use std::{sync::Arc, time::Duration};

use platform::{
    auth::TokenCodec,
    rate_limit::fakes::FakeStore,
    test_support::{capture_logs, runtime_role_pool},
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{error::TenantError, service::PortalTenantsService};
use crate::{
    config::Config,
    modules::portal::auth::{PortalAuthService, PortalSession},
};

/// The service as the worker runs it: the runtime role (S17).
fn service(pool: &PgPool) -> PortalTenantsService {
    let db = runtime_role_pool(pool);
    let tokens = TokenCodec::new(&Config::for_tests().token_key).unwrap();
    let limiter = Arc::new(FakeStore::default());
    let auth = PortalAuthService::new(db.clone(), limiter, tokens, Duration::ZERO, None);
    PortalTenantsService::new(db, auth)
}

async fn account(pool: &PgPool, email: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO portal_accounts (id, email, name) VALUES ($1, $2, 'x')")
        .bind(id)
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    id
}

/// A Lembaga with `owner` as Pemilik, closed `closed` ago, or open.
async fn lembaga(pool: &PgPool, name: &str, owner: Uuid, closed: Option<&str>) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO tenants (id, name, kind, city_code, closed_at)
         VALUES ($1, $2, 'course', '35.78', now() - $3::interval)",
    )
    .bind(id)
    .bind(name)
    .bind(closed)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO portal_members (tenant_id, id, account_id, roles, owner_slot)
         VALUES ($1, uuidv7(), $2, ARRAY['owner'],
                 (SELECT count(*) + 1 FROM portal_members WHERE account_id = $2))",
    )
    .bind(id)
    .bind(owner)
    .execute(pool)
    .await
    .unwrap();
    id
}

/// An invitation that ends in `ends_in`; open, or declined `ended` ago.
async fn invitation(
    pool: &PgPool,
    (tenant, by): (Uuid, Uuid),
    email: &str,
    (ends_in, ended): (&str, Option<&str>),
) {
    sqlx::query(
        "INSERT INTO portal_invitations
                (tenant_id, id, email, roles, invited_by, expires_at, status, ended_at)
         VALUES ($1, uuidv7(), $2, ARRAY['teacher'], $3, now() + $4::interval,
                 CASE WHEN $5::text IS NULL THEN 'open' ELSE 'declined' END, now() - $5::interval)",
    )
    .bind(tenant)
    .bind(email)
    .bind(by)
    .bind(ends_in)
    .bind(ended)
    .execute(pool)
    .await
    .unwrap();
}

async fn send(pool: &PgPool, tenant: Uuid, age: &str) {
    sqlx::query(
        "INSERT INTO portal_invitation_sends (tenant_id, id, sent_at)
         VALUES ($1, uuidv7(), now() - $2::interval)",
    )
    .bind(tenant)
    .bind(age)
    .execute(pool)
    .await
    .unwrap();
}

async fn count(pool: &PgPool, sql: &'static str, tenant: Uuid) -> i64 {
    sqlx::query_scalar(sql)
        .bind(tenant)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The rows of one Lembaga: itself, members, invitations, sends.
async fn rows(pool: &PgPool, tenant: Uuid) -> [i64; 4] {
    [
        count(pool, "SELECT count(*) FROM tenants WHERE id = $1", tenant).await,
        count(
            pool,
            "SELECT count(*) FROM portal_members WHERE tenant_id = $1",
            tenant,
        )
        .await,
        count(
            pool,
            "SELECT count(*) FROM portal_invitations WHERE tenant_id = $1",
            tenant,
        )
        .await,
        count(
            pool,
            "SELECT count(*) FROM portal_invitation_sends WHERE tenant_id = $1",
            tenant,
        )
        .await,
    ]
}

/// A Lembaga closed for more than 30 days, with one row of each kind.
async fn old_lembaga(pool: &PgPool, name: &str, owner: Uuid) -> Uuid {
    let tenant = lembaga(pool, name, owner, Some("30 days 1 minute")).await;
    let email = "new@example.test";
    invitation(pool, (tenant, owner), email, ("1 day", Some("1 hour"))).await;
    send(pool, tenant, "1 hour").await;
    tenant
}

#[sqlx::test]
async fn the_cleanup_deletes_each_lembaga_closed_for_more_than_30_days(pool: PgPool) {
    // AC16, BR21
    let budi = account(&pool, "budi@example.test").await;
    let gone = old_lembaga(&pool, "Gone", budi).await;
    let kept = lembaga(&pool, "Kept", budi, Some("29 days 23 hours")).await;
    let open = lembaga(&pool, "Open", budi, None).await;

    service(&pool).purge_expired().await.unwrap();

    assert_eq!(rows(&pool, gone).await, [0, 0, 0, 0]);
    assert_eq!(rows(&pool, kept).await, [1, 1, 0, 0]);
    assert_eq!(rows(&pool, open).await, [1, 1, 0, 0]);
    let audit: (Uuid, String, Option<String>) = sqlx::query_as(
        "SELECT entity_id, actor_type::text, payload::text FROM audit_logs
          WHERE action = 'portal_tenants.delete' AND tenant_id = $1",
    )
    .bind(gone)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audit, (gone, "system".to_owned(), None));
}

#[sqlx::test]
async fn the_cleanup_ends_and_deletes_only_the_rows_past_their_limit(pool: PgPool) {
    // BR12, D11: each row just inside and just outside its limit, in two Lembaga.
    let budi = account(&pool, "budi@example.test").await;
    let one = lembaga(&pool, "One", budi, None).await;
    let two = lembaga(&pool, "Two", budi, None).await;
    for tenant in [one, two] {
        invitation(&pool, (tenant, budi), "late@x.test", ("-1 second", None)).await;
        invitation(&pool, (tenant, budi), "live@x.test", ("1 minute", None)).await;
        invitation(
            &pool,
            (tenant, budi),
            "old@x.test",
            ("1 day", Some("7 days 1 minute")),
        )
        .await;
        invitation(
            &pool,
            (tenant, budi),
            "recent@x.test",
            ("1 day", Some("6 days 23 hours")),
        )
        .await;
        send(&pool, tenant, "2 days 1 minute").await;
        send(&pool, tenant, "47 hours").await;
    }

    let changed = service(&pool).purge_expired().await.unwrap();

    assert_eq!(changed, 6);
    for tenant in [one, two] {
        let left: Vec<(String, String, bool)> = sqlx::query_as(
            "SELECT email, status, ended_at IS NOT NULL FROM portal_invitations
              WHERE tenant_id = $1 ORDER BY email",
        )
        .bind(tenant)
        .fetch_all(&pool)
        .await
        .unwrap();
        let left: Vec<(&str, &str, bool)> = left
            .iter()
            .map(|(email, status, ended)| (email.as_str(), status.as_str(), *ended))
            .collect();
        assert_eq!(
            left,
            [
                ("late@x.test", "expired", true),
                ("live@x.test", "open", false),
                ("recent@x.test", "declined", true),
            ]
        );
        assert_eq!(rows(&pool, tenant).await[3], 1);
    }
}

#[sqlx::test]
async fn an_invitation_that_ended_8_days_ago_is_deleted_by_the_first_run(pool: PgPool) {
    // BR12: the end is the expiry time, not the time of the run.
    let budi = account(&pool, "budi@example.test").await;
    let one = lembaga(&pool, "One", budi, None).await;
    invitation(&pool, (one, budi), "stale@x.test", ("-8 days", None)).await;

    service(&pool).purge_expired().await.unwrap();

    assert_eq!(rows(&pool, one).await[2], 0);
}

#[sqlx::test]
async fn the_cleanup_works_through_more_rows_than_one_batch(pool: PgPool) {
    // S22
    let budi = account(&pool, "budi@example.test").await;
    let tenant = lembaga(&pool, "Busy", budi, None).await;
    sqlx::query(
        "INSERT INTO portal_invitation_sends (tenant_id, id, sent_at)
         SELECT $1, uuidv7(), now() - interval '3 days' FROM generate_series(1, 2500)",
    )
    .bind(tenant)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(service(&pool).purge_expired().await.unwrap(), 2500);

    assert_eq!(rows(&pool, tenant).await[3], 0);
}

#[sqlx::test]
async fn a_lembaga_that_fails_is_logged_and_does_not_stop_the_next(pool: PgPool) {
    // N7
    let budi = account(&pool, "budi@example.test").await;
    let stuck = old_lembaga(&pool, "Stuck", budi).await;
    let next = old_lembaga(&pool, "Next", budi).await;
    sqlx::raw_sql(
        "CREATE FUNCTION refuse_stuck() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF OLD.name = 'Stuck' THEN RAISE EXCEPTION 'refused'; END IF;
             RETURN OLD;
         END $$;
         CREATE TRIGGER refuse_stuck BEFORE DELETE ON tenants
             FOR EACH ROW EXECUTE FUNCTION refuse_stuck();",
    )
    .execute(&pool)
    .await
    .unwrap();
    let logs = Logs::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .finish();
    let guard = capture_logs(subscriber);

    service(&pool).purge_expired().await.unwrap();
    drop(guard);

    // The failed one keeps everything: one transaction per Lembaga.
    assert_eq!(rows(&pool, stuck).await, [1, 1, 1, 1]);
    assert_eq!(rows(&pool, next).await, [0, 0, 0, 0]);
    let printed = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(printed.contains(&stuck.to_string()), "{printed}");
}

#[derive(Clone, Default)]
struct Logs(Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Logs {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Waits until `n` statements of this database wait for a lock.
async fn wait_for_blocked(pool: &PgPool, n: i64) {
    let waiting = "SELECT count(*) FROM pg_stat_activity
                    WHERE wait_event_type = 'Lock' AND datname = current_database()";
    while sqlx::query_scalar::<_, i64>(waiting)
        .fetch_one(pool)
        .await
        .unwrap()
        < n
    {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[sqlx::test]
async fn a_reopen_and_the_deletion_never_mix(pool: PgPool) {
    // AB16, the reopen holds the lock first: the job waits, reads again, and keeps everything. The
    // reopen starts just inside the 30 days, the job just outside; the test trigger holds the reopen
    // after it took the lock.
    let budi = account(&pool, "budi@example.test").await;
    let tenant = lembaga(
        &pool,
        "Back",
        budi,
        Some("29 days 23 hours 59 minutes 57 seconds"),
    )
    .await;
    let email = "new@example.test";
    invitation(&pool, (tenant, budi), email, ("1 day", Some("1 hour"))).await;
    send(&pool, tenant, "1 hour").await;
    sqlx::raw_sql(
        "CREATE FUNCTION hold_reopen() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN PERFORM pg_advisory_xact_lock(4714); RETURN NEW; END $$;
         CREATE TRIGGER hold_reopen BEFORE UPDATE ON tenants
             FOR EACH ROW EXECUTE FUNCTION hold_reopen();",
    )
    .execute(&pool)
    .await
    .unwrap();
    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(4714)")
        .execute(&mut *holder)
        .await
        .unwrap();
    let service = service(&pool);
    let session = PortalSession::for_tests(budi, "budi@example.test");
    let late_job = async {
        wait_for_blocked(&pool, 1).await;
        let past = "SELECT closed_at < clock_timestamp() - interval '30 days' FROM tenants";
        while !sqlx::query_scalar::<_, bool>(past)
            .fetch_one(&pool)
            .await
            .unwrap()
        {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        service.purge_expired().await
    };
    let release = async {
        wait_for_blocked(&pool, 2).await;
        holder.commit().await.unwrap();
    };

    let (reopened, purged, ()) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(service.reopen(&session, tenant), late_job, release)
    })
    .await
    .unwrap();

    reopened.unwrap();
    purged.unwrap();
    assert_eq!(rows(&pool, tenant).await, [1, 1, 1, 1]);
    let audits = "SELECT count(*) FROM audit_logs
                   WHERE action = 'portal_tenants.reopen' AND tenant_id = $1";
    assert_eq!(count(&pool, audits, tenant).await, 1);
}

#[sqlx::test]
async fn a_reopen_that_waits_for_the_deletion_finds_nothing(pool: PgPool) {
    // AB16, the job holds the lock first: the reopen waits behind it and gets `not_a_member`.
    let budi = account(&pool, "budi@example.test").await;
    let tenant = old_lembaga(&pool, "Gone", budi).await;
    let service = service(&pool);
    let session = PortalSession::for_tests(budi, "budi@example.test");
    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM tenants WHERE id = $1 FOR NO KEY UPDATE")
        .bind(tenant)
        .execute(&mut *holder)
        .await
        .unwrap();
    let late = async {
        wait_for_blocked(&pool, 1).await;
        service.reopen(&session, tenant).await
    };
    let release = async {
        wait_for_blocked(&pool, 2).await;
        holder.commit().await.unwrap();
    };

    let (purged, reopened, ()) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(service.purge_expired(), late, release)
    })
    .await
    .unwrap();

    purged.unwrap();
    assert!(
        matches!(reopened, Err(TenantError::NotAMember)),
        "{reopened:?}"
    );
    assert_eq!(rows(&pool, tenant).await, [0, 0, 0, 0]);
}
