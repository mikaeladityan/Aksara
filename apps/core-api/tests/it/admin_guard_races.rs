//! The last-Super-Admin guard (BR6) takes its lock at COMMIT. An action that writes a guarded column must take that
//! lock first, or it deadlocks with an action that already holds it (D14).

use std::time::Duration;

use axum::{http::StatusCode, response::Response};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{ADMIN_PASSWORD, TestApp};

/// The value of `ADMIN_SUPER_ADMIN_LOCK_KEY` in `modules/admin`.
const SUPER_ADMIN_LOCK: i64 = 7_243_051_900_001;

/// Runs `request` while another action holds the Super Admin lock. When the request waits, that action locks the
/// row `next`, as a create, a reset, or a suspend does, and then commits.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn during_a_guarded_action(
    pool: &PgPool,
    next: &'static str,
    id: Uuid,
    request: impl Future<Output = Response>,
) -> (StatusCode, bool) {
    let mut other = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(SUPER_ADMIN_LOCK)
        .execute(&mut *other)
        .await
        .unwrap();
    let action = async {
        let waiting = "SELECT count(*) FROM pg_stat_activity
                        WHERE wait_event_type = 'Lock' AND datname = current_database()";
        while sqlx::query_scalar::<_, i64>(waiting)
            .fetch_one(pool)
            .await
            .unwrap()
            == 0
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let locked = sqlx::query(next)
            .bind(id)
            .execute(&mut *other)
            .await
            .is_ok();
        locked && other.commit().await.is_ok()
    };
    let (response, action) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(request, action)
    })
    .await
    .unwrap();
    (response.status(), action)
}

const LOCK_ROLE: &str = "SELECT 1 FROM admin_roles WHERE id = (SELECT role_id FROM admin_accounts WHERE id = $1) FOR UPDATE";
const LOCK_ACCOUNT: &str = "SELECT 1 FROM admin_accounts WHERE id = $1 FOR UPDATE";

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn temporary_password_change(pool: PgPool, next: &'static str) {
    let app = TestApp::new(pool.clone()).await;
    app.seed_admin("root@example.com", true, &[]).await;
    let account = app.seed_admin("a@example.com", false, &[]).await;
    let token = app.session_token(account).await;
    sqlx::query("UPDATE admin_accounts SET password_reset_required = true WHERE id = $1")
        .bind(account)
        .execute(&pool)
        .await
        .unwrap();
    let body =
        json!({ "current_password": ADMIN_PASSWORD, "new_password": "a brand new password" });

    let change = app.post_json("/admin/me/password", Some(&token), &body);
    let outcome = during_a_guarded_action(&pool, next, account, change).await;

    assert_eq!(outcome, (StatusCode::NO_CONTENT, true));
}

#[sqlx::test]
async fn a_temporary_password_change_survives_a_create_on_the_same_role(pool: PgPool) {
    temporary_password_change(pool, LOCK_ROLE).await;
}

#[sqlx::test]
async fn a_temporary_password_change_survives_an_operator_action_on_the_account(pool: PgPool) {
    temporary_password_change(pool, LOCK_ACCOUNT).await;
}

#[sqlx::test]
async fn a_reactivate_survives_another_operator_action_on_the_account(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let root = app.admin_token("root@example.com", true, &[]).await;
    let account = app.seed_admin("a@example.com", false, &[]).await;
    sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
        .bind(account)
        .execute(&pool)
        .await
        .unwrap();
    let uri = format!("/admin/accounts/{account}/reactivate");
    let body = json!({ "reason": "needed for the audit" });

    let request = app.post_json(&uri, Some(&root), &body);
    let outcome = during_a_guarded_action(&pool, LOCK_ACCOUNT, account, request).await;

    assert_eq!(outcome, (StatusCode::OK, true));
}
