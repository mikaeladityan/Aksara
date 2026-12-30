//! Service tests of the admin_auth module: real Postgres, no Redis (a fake counter store).

use std::{
    net::IpAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use futures::future::join_all;
use secrecy::SecretString;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing_subscriber::{Layer, layer::Context, layer::SubscriberExt};
use uuid::Uuid;

use super::{
    error::AdminAuthError,
    service::LoginInput,
    test_support::{
        BrokenStore, TEST_PASSWORD, seed_account, seed_spare_super_admin, service,
        service_with_store, tokens, weak_hash_of_test_password,
    },
};
use crate::permission::Actor;
use platform::auth::password::{
    needs_rehash,
    probe::{VERIFY_COUNTER, VERIFY_PAUSE, VerifyPause},
};

fn secret(text: &str) -> SecretString {
    SecretString::from(text.to_owned())
}

fn ip(last: u8) -> Option<IpAddr> {
    Some(IpAddr::from([203, 0, 113, last]))
}

fn input(email: &str, password: &str) -> LoginInput {
    LoginInput {
        email: email.to_owned(),
        password: secret(password),
        ip: ip(1),
        user_agent: Some("Mozilla/5.0 test".to_owned()),
    }
}

/// Runs `fut` and returns its output with the number of Argon2 verifications it made (BR3).
async fn verifications<F: std::future::Future>(fut: F) -> (F::Output, usize) {
    let counter = Arc::new(AtomicUsize::new(0));
    let output = VERIFY_COUNTER.scope(Arc::clone(&counter), fut).await;
    (output, counter.load(Ordering::SeqCst))
}

async fn audit_actions(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT action FROM audit_logs ORDER BY created_at, id")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn live_sessions(pool: &PgPool, account_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM admin_sessions WHERE account_id = $1 AND revoked_at IS NULL",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn failed_count(pool: &PgPool, account_id: Uuid) -> i16 {
    sqlx::query_scalar("SELECT failed_login_count FROM admin_accounts WHERE id = $1")
        .bind(account_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

// ---- login ----

#[sqlx::test]
async fn login_issues_a_token_for_a_new_session_and_audits_it(pool: PgPool) {
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);

    let out = svc
        .login(input("a@example.com", TEST_PASSWORD))
        .await
        .unwrap()
        .signed_in();

    let claims = tokens().verify(&out.token).unwrap();
    assert_eq!(live_sessions(&pool, seed.account_id).await, 1);
    let stored: (Uuid, Option<String>, Option<String>) =
        sqlx::query_as("SELECT id, host(ip), user_agent FROM admin_sessions WHERE account_id = $1")
            .bind(seed.account_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored.0, claims.sid);
    assert_eq!(stored.1.as_deref(), Some("203.0.113.1"));
    assert_eq!(stored.2.as_deref(), Some("Mozilla/5.0 test"));
    let lifetime = (out.expires_at - time::OffsetDateTime::now_utc()).whole_minutes();
    assert!((479..=480).contains(&lifetime), "lifetime {lifetime} min");
    assert_eq!(
        out.expires_at.unix_timestamp(),
        claims.expires_at.unix_timestamp()
    );
    assert_eq!(audit_actions(&pool).await, ["admin_auth.login"]);
    let stamped: bool =
        sqlx::query_scalar("SELECT last_login_at IS NOT NULL FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(stamped);
}

#[sqlx::test]
async fn login_accepts_the_email_in_any_case_with_spaces(pool: PgPool) {
    seed_account(&pool, "a@example.com", &[], false).await;

    let out = service(&pool)
        .login(input("  A@Example.COM ", TEST_PASSWORD))
        .await;

    assert!(out.is_ok());
}

#[sqlx::test]
async fn every_failure_path_is_invalid_credentials_and_costs_one_verify(pool: PgPool) {
    // AB2 / BR3: unknown email, wrong password, suspended, and locked look the same and each run
    // exactly one Argon2 verification. The test counts calls, not wall time.
    seed_spare_super_admin(&pool).await;
    seed_account(&pool, "wrong@example.com", &[], false).await;
    let suspended = seed_account(&pool, "suspended@example.com", &[], false).await;
    let locked = seed_account(&pool, "locked@example.com", &[], false).await;
    sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
        .bind(suspended.account_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE admin_accounts SET locked_until = now() + interval '10 minutes' WHERE id = $1",
    )
    .bind(locked.account_id)
    .execute(&pool)
    .await
    .unwrap();
    let svc = service(&pool);

    for (email, password) in [
        ("nobody@example.com", TEST_PASSWORD),
        ("wrong@example.com", "not the password"),
        ("suspended@example.com", TEST_PASSWORD),
        ("locked@example.com", TEST_PASSWORD),
    ] {
        let (result, count) = verifications(svc.login(input(email, password))).await;

        assert!(
            matches!(result, Err(AdminAuthError::InvalidCredentials)),
            "{email}: {result:?}"
        );
        assert_eq!(count, 1, "{email}");
    }
}

#[sqlx::test]
async fn an_unknown_email_writes_no_audit_row_and_no_session(pool: PgPool) {
    let result = service(&pool)
        .login(input("nobody@example.com", "whatever"))
        .await;

    assert!(matches!(result, Err(AdminAuthError::InvalidCredentials)));
    assert!(audit_actions(&pool).await.is_empty());
}

#[sqlx::test]
async fn a_wrong_password_counts_one_failure_and_audits_it(pool: PgPool) {
    let seed = seed_account(&pool, "a@example.com", &[], false).await;

    let result = service(&pool)
        .login(input("a@example.com", "not the password"))
        .await;

    assert!(matches!(result, Err(AdminAuthError::InvalidCredentials)));
    assert_eq!(failed_count(&pool, seed.account_id).await, 1);
    assert_eq!(audit_actions(&pool).await, ["admin_auth.login_failed"]);
    assert_eq!(live_sessions(&pool, seed.account_id).await, 0);
}

#[sqlx::test]
async fn five_wrong_passwords_lock_the_account_even_against_the_right_one(pool: PgPool) {
    // AB1: the 6th attempt, with the right password, is refused and counts nothing new.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    for _ in 0..5 {
        let _ = svc.login(input("a@example.com", "not the password")).await;
    }

    let (sixth, count) = verifications(svc.login(input("a@example.com", TEST_PASSWORD))).await;

    assert!(matches!(sixth, Err(AdminAuthError::InvalidCredentials)));
    assert_eq!(count, 1);
    assert_eq!(live_sessions(&pool, seed.account_id).await, 0);
    assert_eq!(
        audit_actions(&pool).await,
        [
            "admin_auth.login_failed",
            "admin_auth.login_failed",
            "admin_auth.login_failed",
            "admin_auth.login_failed",
            "admin_auth.login_failed",
            "admin_auth.locked"
        ]
        .map(str::to_owned)
    );
    assert_eq!(failed_count(&pool, seed.account_id).await, 0);
}

#[sqlx::test]
async fn a_right_password_clears_earlier_failures(pool: PgPool) {
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    for _ in 0..3 {
        let _ = svc.login(input("a@example.com", "not the password")).await;
    }

    svc.login(input("a@example.com", TEST_PASSWORD))
        .await
        .unwrap();

    assert_eq!(failed_count(&pool, seed.account_id).await, 0);
}

#[sqlx::test]
async fn the_eleventh_login_revokes_the_oldest_session(pool: PgPool) {
    // BR7
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let mut sids = Vec::new();
    for _ in 0..11 {
        let out = svc
            .login(input("a@example.com", TEST_PASSWORD))
            .await
            .unwrap()
            .signed_in();
        sids.push(tokens().verify(&out.token).unwrap().sid);
    }

    assert_eq!(live_sessions(&pool, seed.account_id).await, 10);
    let revoked: bool =
        sqlx::query_scalar("SELECT revoked_at IS NOT NULL FROM admin_sessions WHERE id = $1")
            .bind(sids[0])
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(revoked);
}

#[sqlx::test]
async fn twenty_parallel_logins_keep_the_session_cap_and_do_not_deadlock(pool: PgPool) {
    // AB12: the Account row lock serializes the trim, so the cap holds.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);

    let results = join_all((0..20).map(|_| svc.login(input("a@example.com", TEST_PASSWORD)))).await;

    assert!(results.iter().all(Result::is_ok), "{results:?}");
    assert_eq!(live_sessions(&pool, seed.account_id).await, 10);
}

/// Starts `fut` with every Argon2 verify paused, waits for the first verify, and returns the
/// pause handle with the running task. The test resumes the verify when it is done looking.
async fn paused_at_verify<F>(fut: F) -> (Arc<VerifyPause>, tokio::task::JoinHandle<F::Output>)
where
    F: std::future::Future + Send + 'static,
    F::Output: Send + 'static,
{
    let pause = Arc::new(VerifyPause::default());
    let task = tokio::spawn(VERIFY_PAUSE.scope(Arc::clone(&pause), fut));
    pause.started.notified().await;
    (pause, task)
}

/// True when another transaction holds a row lock on the `Account`.
async fn account_row_is_locked(pool: &PgPool, account_id: Uuid) -> bool {
    let mut tx = pool.begin().await.unwrap();
    let free: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM admin_accounts WHERE id = $1 FOR UPDATE SKIP LOCKED")
            .bind(account_id)
            .fetch_optional(&mut *tx)
            .await
            .unwrap();
    tx.rollback().await.unwrap();
    free.is_none()
}

#[sqlx::test]
async fn login_holds_no_account_lock_and_no_connection_while_the_password_verifies(pool: PgPool) {
    // AB12: Argon2 is slow. A lock or a pooled connection held across it serializes parallel
    // logins of one Account and exhausts the pool (S22).
    // A pool of one connection: if the login holds it, the test cannot get it.
    let one = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(2))
        .connect_with((*pool.connect_options()).clone())
        .await
        .unwrap();
    for password in [TEST_PASSWORD, "not the password"] {
        let seed = seed_account(
            &pool,
            &format!("{}@example.com", password.len()),
            &[],
            false,
        )
        .await;
        let svc = service(&one);
        let email = seed.email.clone();
        let (pause, task) =
            paused_at_verify(async move { svc.login(input(&email, password)).await }).await;

        let locked = account_row_is_locked(&pool, seed.account_id).await;
        let free_connection = one.acquire().await.is_ok();
        pause.resume.notify_one();
        let _ = task.await.unwrap();

        assert!(
            !locked,
            "{password}: the Account row is locked during the verify"
        );
        assert!(
            free_connection,
            "{password}: login holds a connection during the verify"
        );
    }
}

#[sqlx::test]
async fn a_lock_or_a_new_password_during_the_verify_refuses_the_login(pool: PgPool) {
    // The verify runs before the row lock, so the login checks the row again under the lock.
    let changes = [
        "UPDATE admin_accounts SET locked_until = now() + interval '15 minutes' WHERE id = $1",
        "UPDATE admin_accounts SET status = 'suspended' WHERE id = $1",
        // What `change_password` writes. The hash is of the same password, so only the change
        // time tells the login that the password it verified is old.
        "UPDATE admin_accounts SET password_hash = $2, password_changed_at = now() + interval '1 second' WHERE id = $1",
    ];
    let other_hash = weak_hash_of_test_password();
    seed_spare_super_admin(&pool).await;
    for (n, change) in changes.into_iter().enumerate() {
        let seed = seed_account(&pool, &format!("{n}@example.com"), &[], false).await;
        let svc = service(&pool);
        let email = seed.email.clone();
        let (pause, task) =
            paused_at_verify(async move { svc.login(input(&email, TEST_PASSWORD)).await }).await;

        sqlx::query(change)
            .bind(seed.account_id)
            .bind(&other_hash)
            .execute(&pool)
            .await
            .unwrap();
        pause.resume.notify_one();
        let result = task.await.unwrap();

        assert!(
            matches!(result, Err(AdminAuthError::InvalidCredentials)),
            "{change}: {result:?}"
        );
        assert_eq!(live_sessions(&pool, seed.account_id).await, 0, "{change}");
    }
}

#[sqlx::test]
async fn password_change_holds_no_account_lock_while_the_password_verifies(pool: PgPool) {
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let sid = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);
    let (pause, task) = paused_at_verify(async move {
        svc.change_password(&actor, sid, change(TEST_PASSWORD, "a brand new password"))
            .await
    })
    .await;

    let locked = account_row_is_locked(&pool, seed.account_id).await;
    pause.resume.notify_one();
    let result = task.await.unwrap();

    assert!(!locked, "the Account row is locked during the verify");
    assert!(result.is_ok(), "{result:?}");
}

#[sqlx::test]
async fn two_logins_that_both_verify_a_weak_hash_both_succeed(pool: PgPool) {
    // BR2: a rehash changes the stored hash, not the password. The second login must not see
    // the first login's rehash as a password change.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    sqlx::query("UPDATE admin_accounts SET password_hash = $2 WHERE id = $1")
        .bind(seed.account_id)
        .bind(weak_hash_of_test_password())
        .execute(&pool)
        .await
        .unwrap();
    let (svc_a, svc_b) = (service(&pool), service(&pool));
    let (pause_a, task_a) =
        paused_at_verify(async move { svc_a.login(input("a@example.com", TEST_PASSWORD)).await })
            .await;
    let (pause_b, task_b) =
        paused_at_verify(async move { svc_b.login(input("a@example.com", TEST_PASSWORD)).await })
            .await;

    pause_a.resume.notify_one();
    let first = task_a.await.unwrap();
    pause_b.resume.notify_one();
    let second = task_b.await.unwrap();

    assert!(first.is_ok(), "{first:?}");
    assert!(second.is_ok(), "{second:?}");
    assert_eq!(live_sessions(&pool, seed.account_id).await, 2);
}

#[sqlx::test]
async fn a_suspension_during_the_verify_refuses_the_password_change(pool: PgPool) {
    // BR10: a suspended Account fails every request, also one that started before the suspension.
    seed_spare_super_admin(&pool).await;
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let sid = login_sid(&svc, "a@example.com").await;
    let other = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);
    let (pause, task) = paused_at_verify(async move {
        svc.change_password(&actor, sid, change(TEST_PASSWORD, "a brand new password"))
            .await
    })
    .await;

    sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
        .bind(seed.account_id)
        .execute(&pool)
        .await
        .unwrap();
    pause.resume.notify_one();
    let result = task.await.unwrap();

    assert!(
        matches!(result, Err(AdminAuthError::AccountNotFound)),
        "{result:?}"
    );
    let hash_unchanged: bool =
        sqlx::query_scalar("SELECT password_hash = $2 FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .bind(super::test_support::TEST_PASSWORD_HASH)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(hash_unchanged);
    assert_eq!(live_sessions(&pool, seed.account_id).await, 2, "{other}");
}

#[sqlx::test]
async fn a_rehash_during_the_verify_does_not_refuse_the_password_change(pool: PgPool) {
    // BR2 / BR8: only a real password change (password_changed_at) makes the checked password old.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let sid = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);
    let (pause, task) = paused_at_verify(async move {
        svc.change_password(&actor, sid, change(TEST_PASSWORD, "a brand new password"))
            .await
    })
    .await;

    // What `rehash_password` writes: a new hash of the same password, no change time.
    sqlx::query("UPDATE admin_accounts SET password_hash = $2 WHERE id = $1")
        .bind(seed.account_id)
        .bind(weak_hash_of_test_password())
        .execute(&pool)
        .await
        .unwrap();
    pause.resume.notify_one();
    let result = task.await.unwrap();

    assert!(result.is_ok(), "{result:?}");
}

#[sqlx::test]
async fn parallel_wrong_passwords_lock_once_and_lose_no_count(pool: PgPool) {
    // AB13: after the lock, further attempts count nothing, so exactly one lock exists.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);

    join_all((0..20).map(|_| svc.login(input("a@example.com", "not the password")))).await;

    let actions = audit_actions(&pool).await;
    assert_eq!(
        actions.iter().filter(|a| *a == "admin_auth.locked").count(),
        1
    );
    assert_eq!(
        actions
            .iter()
            .filter(|a| *a == "admin_auth.login_failed")
            .count(),
        5
    );
    assert_eq!(failed_count(&pool, seed.account_id).await, 0);
}

#[sqlx::test]
async fn a_weak_stored_hash_is_replaced_after_a_successful_login(pool: PgPool) {
    // BR2
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let weak = weak_hash_of_test_password();
    sqlx::query("UPDATE admin_accounts SET password_hash = $2 WHERE id = $1")
        .bind(seed.account_id)
        .bind(&weak)
        .execute(&pool)
        .await
        .unwrap();
    assert!(needs_rehash(&weak));
    let svc = service(&pool);

    svc.login(input("a@example.com", TEST_PASSWORD))
        .await
        .unwrap();

    let stored: String =
        sqlx::query_scalar("SELECT password_hash FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!needs_rehash(&stored));
    // The new hash still accepts the password.
    svc.login(input("a@example.com", TEST_PASSWORD))
        .await
        .unwrap();
}

#[sqlx::test]
async fn the_twenty_first_attempt_from_one_ip_is_rate_limited_before_any_account_work(
    pool: PgPool,
) {
    // BR5
    seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    for _ in 0..20 {
        let _ = svc.login(input("nobody@example.com", "x")).await;
    }

    let (blocked, count) = verifications(svc.login(input("a@example.com", TEST_PASSWORD))).await;

    assert!(
        matches!(blocked, Err(AdminAuthError::RateLimited { retry_after_secs }) if retry_after_secs > 0),
        "{blocked:?}"
    );
    assert_eq!(count, 0, "a rate-limited attempt runs no hash");
    // Another address is not affected.
    let other = LoginInput {
        ip: ip(2),
        ..input("a@example.com", TEST_PASSWORD)
    };
    assert!(svc.login(other).await.is_ok());
}

#[sqlx::test]
async fn a_failing_limit_store_blocks_login_and_creates_no_session(pool: PgPool) {
    // Plan N5: fail closed.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service_with_store(&pool, Arc::new(BrokenStore));

    let result = svc.login(input("a@example.com", TEST_PASSWORD)).await;

    assert!(
        matches!(result, Err(AdminAuthError::LimitStoreUnavailable)),
        "{result:?}"
    );
    assert_eq!(live_sessions(&pool, seed.account_id).await, 0);
}

/// Collects every formatted field of every event.
struct Capture(Arc<Mutex<String>>);

impl<S: tracing::Subscriber> Layer<S> for Capture {
    fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
        struct Visit<'a>(&'a mut String);
        impl tracing::field::Visit for Visit<'_> {
            fn record_debug(&mut self, f: &tracing::field::Field, v: &dyn std::fmt::Debug) {
                self.0.push_str(&format!("{}={v:?} ", f.name()));
            }
        }
        if let Ok(mut out) = self.0.lock() {
            event.record(&mut Visit(&mut out));
        }
    }
}

#[sqlx::test]
async fn a_failed_login_writes_no_secret_to_the_log_or_the_audit_payload(pool: PgPool) {
    // AB11 / S03
    seed_account(&pool, "a@example.com", &[], false).await;
    let logged = Arc::new(Mutex::new(String::new()));
    let _guard = platform::test_support::capture_logs(
        tracing_subscriber::registry().with(Capture(Arc::clone(&logged))),
    );

    let _ = service(&pool)
        .login(input("a@example.com", "hunter2-wrong-password"))
        .await;
    let _ = service(&pool)
        .login(input("nobody@example.com", "hunter2-wrong-password"))
        .await;

    let logged = logged.lock().unwrap().clone();
    assert!(!logged.is_empty(), "the capture must see the log");
    assert!(!logged.contains("hunter2-wrong-password"), "{logged}");
    assert!(!logged.contains("nobody@example.com"), "{logged}");
    let payloads: Vec<Option<serde_json::Value>> =
        sqlx::query_scalar("SELECT payload FROM audit_logs")
            .fetch_all(&pool)
            .await
            .unwrap();
    let dump = format!("{payloads:?}");
    assert!(
        !dump.contains("hunter2") && !dump.contains("argon2") && !dump.contains("password"),
        "{dump}"
    );
}

// ---- logout ----

#[sqlx::test]
async fn logout_revokes_only_the_named_session_and_audits_once(pool: PgPool) {
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let first = tokens()
        .verify(
            &svc.login(input("a@example.com", TEST_PASSWORD))
                .await
                .unwrap()
                .signed_in()
                .token,
        )
        .unwrap()
        .sid;
    let second = tokens()
        .verify(
            &svc.login(input("a@example.com", TEST_PASSWORD))
                .await
                .unwrap()
                .signed_in()
                .token,
        )
        .unwrap()
        .sid;
    let actor = Actor::new(seed.account_id, [], false);

    svc.logout(&actor, first).await.unwrap();
    svc.logout(&actor, first).await.unwrap(); // repeating is harmless

    assert_eq!(live_sessions(&pool, seed.account_id).await, 1);
    let live: Uuid = sqlx::query_scalar("SELECT id FROM admin_sessions WHERE revoked_at IS NULL")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(live, second);
    let logouts = audit_actions(&pool)
        .await
        .into_iter()
        .filter(|a| a == "admin_auth.logout")
        .count();
    assert_eq!(logouts, 1);
}

// ---- the signed-in Account's own data (T10) ----

use super::service::{ChangePasswordInput, permissions_of};
use crate::permission::Permission;

fn change(current: &str, new: &str) -> ChangePasswordInput {
    ChangePasswordInput {
        current_password: secret(current),
        new_password: secret(new),
        email: "a@example.com".to_owned(),
        name: "Test Admin".to_owned(),
        ip: ip(1),
    }
}

/// Logs in and returns the session id of the token.
async fn login_sid(svc: &super::service::AdminAuthService, email: &str) -> Uuid {
    let out = svc
        .login(input(email, TEST_PASSWORD))
        .await
        .unwrap()
        .signed_in();
    tokens().verify(&out.token).unwrap().sid
}

#[sqlx::test]
async fn a_password_change_revokes_every_other_session_and_keeps_the_current_one(pool: PgPool) {
    // AB8 / BR8
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let current = login_sid(&svc, "a@example.com").await;
    let other_a = login_sid(&svc, "a@example.com").await;
    let other_b = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);

    svc.change_password(
        &actor,
        current,
        change(TEST_PASSWORD, "a brand new password"),
    )
    .await
    .unwrap();

    let live: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM admin_sessions WHERE revoked_at IS NULL")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(live, [current]);
    assert!(![other_a, other_b].contains(&current));
    assert!(
        svc.login(input("a@example.com", TEST_PASSWORD))
            .await
            .is_err()
    );
    assert!(
        svc.login(input("a@example.com", "a brand new password"))
            .await
            .is_ok()
    );
    let stored: String =
        sqlx::query_scalar("SELECT password_hash FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!needs_rehash(&stored));
    assert!(
        audit_actions(&pool)
            .await
            .contains(&"admin_auth.password_change".to_owned())
    );
}

#[sqlx::test]
async fn a_wrong_current_password_is_a_field_error_and_changes_nothing(pool: PgPool) {
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let current = login_sid(&svc, "a@example.com").await;
    let other = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);

    let result = svc
        .change_password(
            &actor,
            current,
            change("not the password", "a brand new password"),
        )
        .await;

    assert!(
        matches!(result, Err(AdminAuthError::WrongCurrentPassword)),
        "{result:?}"
    );
    assert_eq!(live_sessions(&pool, seed.account_id).await, 2);
    assert!(
        svc.login(input("a@example.com", TEST_PASSWORD))
            .await
            .is_ok()
    );
    let _ = other;
}

/// The operator who set a temporary password knows it, so the forced change must replace it.
#[sqlx::test]
async fn the_current_password_is_not_a_new_password(pool: PgPool) {
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    seed_spare_super_admin(&pool).await;
    sqlx::query("UPDATE admin_accounts SET password_reset_required = true WHERE id = $1")
        .bind(seed.account_id)
        .execute(&pool)
        .await
        .unwrap();
    let svc = service(&pool);
    let sid = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);

    let result = svc
        .change_password(&actor, sid, change(TEST_PASSWORD, TEST_PASSWORD))
        .await;

    assert!(
        matches!(result, Err(AdminAuthError::SamePassword)),
        "{result:?}"
    );
    let still_required: bool =
        sqlx::query_scalar("SELECT password_reset_required FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(still_required);
}

#[sqlx::test]
async fn password_change_failures_lock_the_account_with_the_login_counter(pool: PgPool) {
    // AB14 / BR15: three wrong logins plus two wrong current passwords reach the threshold of 5.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let sid = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);
    for _ in 0..3 {
        let _ = svc.login(input("a@example.com", "not the password")).await;
    }
    let fourth = svc
        .change_password(&actor, sid, change("wrong", "a brand new password"))
        .await;
    let fifth = svc
        .change_password(&actor, sid, change("wrong", "a brand new password"))
        .await;
    let sixth = svc
        .change_password(&actor, sid, change(TEST_PASSWORD, "a brand new password"))
        .await;

    assert!(matches!(fourth, Err(AdminAuthError::WrongCurrentPassword)));
    assert!(
        matches!(fifth, Err(AdminAuthError::AccountLocked { retry_after_secs }) if (890..=900).contains(&retry_after_secs)),
        "{fifth:?}"
    );
    assert!(
        matches!(sixth, Err(AdminAuthError::AccountLocked { .. })),
        "{sixth:?}"
    );
    // The right current password did not change the password while locked.
    assert!(
        svc.login(input("a@example.com", TEST_PASSWORD))
            .await
            .is_err(),
        "login is locked too"
    );
    let hash_unchanged: bool =
        sqlx::query_scalar("SELECT password_hash = $2 FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .bind(super::test_support::TEST_PASSWORD_HASH)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(hash_unchanged);
}

#[sqlx::test]
async fn the_session_list_marks_the_current_session(pool: PgPool) {
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let first = login_sid(&svc, "a@example.com").await;
    let second = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);

    let list = svc.list_sessions(&actor, second).await.unwrap();

    assert_eq!(list.len(), 2);
    assert_eq!(list[0].row.id, second); // newest first
    assert!(list[0].current);
    assert_eq!(list[1].row.id, first);
    assert!(!list[1].current);
}

#[sqlx::test]
async fn revoking_a_session_audits_it_and_hides_other_accounts_sessions(pool: PgPool) {
    // S05: a session of another Account is "not found", not "forbidden".
    let mine = seed_account(&pool, "me@example.com", &[], false).await;
    let theirs = seed_account(&pool, "them@example.com", &[], false).await;
    let svc = service(&pool);
    let my_session = login_sid(&svc, "me@example.com").await;
    let their_session = login_sid(&svc, "them@example.com").await;
    let actor = Actor::new(mine.account_id, [], false);

    let foreign = svc.revoke_session(&actor, their_session).await;
    svc.revoke_session(&actor, my_session).await.unwrap();
    let again = svc.revoke_session(&actor, my_session).await;

    assert!(matches!(foreign, Err(AdminAuthError::SessionNotFound)));
    assert!(matches!(again, Err(AdminAuthError::SessionNotFound)));
    assert_eq!(live_sessions(&pool, theirs.account_id).await, 1);
    assert_eq!(live_sessions(&pool, mine.account_id).await, 0);
    let revokes = audit_actions(&pool)
        .await
        .into_iter()
        .filter(|a| a == "admin_auth.session_revoke")
        .count();
    assert_eq!(revokes, 1);
}

#[test]
fn permissions_of_ignores_unknown_keys_and_all_permissions_lists_every_key() {
    let unknown = ["gone:old".to_owned(), "also:unknown".to_owned()];

    assert!(permissions_of(false, &unknown).is_empty());
    assert_eq!(permissions_of(true, &unknown), Permission::ADMIN.to_vec());
}

#[test]
fn a_key_of_another_domain_never_reaches_an_admin() {
    // S20: a key outside the registry gives nothing.
    let stored = ["portal_exams:read".to_owned(), "admin_org:read".to_owned()];

    let listed = permissions_of(false, &stored);

    assert_eq!(listed, [Permission::AdminOrgRead]);
}

#[sqlx::test]
async fn password_change_attempts_count_in_the_login_ip_bucket(pool: PgPool) {
    // BR15: one bucket per client IP for login and password change together. 1 login + 19 changes
    // use the 20 attempts; the 21st is refused before any hash runs.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let svc = service(&pool);
    let sid = login_sid(&svc, "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);
    for _ in 0..19 {
        let _ = svc
            .change_password(&actor, sid, change("wrong", "a brand new password"))
            .await;
    }

    let (blocked, count) = verifications(svc.change_password(
        &actor,
        sid,
        change(TEST_PASSWORD, "a brand new password"),
    ))
    .await;

    assert!(
        matches!(blocked, Err(AdminAuthError::RateLimited { retry_after_secs }) if retry_after_secs > 0),
        "{blocked:?}"
    );
    assert_eq!(count, 0, "a rate-limited attempt runs no hash");
}

#[sqlx::test]
async fn password_change_fails_closed_when_the_limit_store_is_down(pool: PgPool) {
    // Plan N5 holds for every route that spends the IP bucket.
    let seed = seed_account(&pool, "a@example.com", &[], false).await;
    let sid = login_sid(&service(&pool), "a@example.com").await;
    let actor = Actor::new(seed.account_id, [], false);
    let svc = service_with_store(&pool, Arc::new(BrokenStore));

    let result = svc
        .change_password(&actor, sid, change(TEST_PASSWORD, "a brand new password"))
        .await;

    assert!(
        matches!(result, Err(AdminAuthError::LimitStoreUnavailable)),
        "{result:?}"
    );
    let unchanged: bool =
        sqlx::query_scalar("SELECT password_hash = $2 FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .bind(super::test_support::TEST_PASSWORD_HASH)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(unchanged);
}
