//! The session check on `/admin/*`, through the real router (S20, S25).

use crate::common::{ADMIN_PASSWORD, TestApp, body_json};
use axum::{http::StatusCode, response::Response};
use serde_json::json;
use sqlx::PgPool;
use std::time::Duration;
use uuid::Uuid;

#[sqlx::test]
async fn admin_route_without_a_token_is_401(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/admin/me", None).await;

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(body_json(res).await["code"], "unauthorized");
}

#[sqlx::test]
async fn admin_route_with_a_garbage_token_is_401(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/admin/me", Some("garbage")).await;

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn a_live_session_passes_the_middleware(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = app
        .admin_token("a@example.com", false, &["m_one:read"])
        .await;

    let res = app.get("/admin/me", Some(&token)).await;

    assert_eq!(res.status(), StatusCode::OK);
}

#[sqlx::test]
async fn a_revoked_session_is_401_through_the_router(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = app.admin_token("a@example.com", false, &[]).await;
    assert_ne!(
        app.get("/admin/me", Some(&token)).await.status(),
        StatusCode::UNAUTHORIZED
    );

    app.revoke_all_sessions().await;

    assert_eq!(
        app.get("/admin/me", Some(&token)).await.status(),
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn a_route_outside_admin_ignores_a_bad_bearer_token(pool: PgPool) {
    // S20: the admin check acts on `/admin` only.
    let app = TestApp::new(pool).await;

    let res = app.get("/health", Some("garbage")).await;

    assert_eq!(res.status(), StatusCode::OK);
}

/// Runs `request` while another transaction holds the `Account` row. That transaction stores a
/// session after the request began, as a parallel sign-in does, and then commits.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn with_a_sign_in_meanwhile(
    pool: &PgPool,
    account: Uuid,
    request: impl Future<Output = Response>,
) -> Response {
    let mut sign_in = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM admin_accounts WHERE id = $1 FOR UPDATE")
        .bind(account)
        .execute(&mut *sign_in)
        .await
        .unwrap();
    let store = async {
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
        sqlx::query(
            "INSERT INTO admin_sessions (id, account_id, created_at, last_seen_at, expires_at)
             VALUES ($1, $2, clock_timestamp(), clock_timestamp(), now() + interval '8 hours')",
        )
        .bind(Uuid::now_v7())
        .bind(account)
        .execute(&mut *sign_in)
        .await
        .unwrap();
        sign_in.commit().await.unwrap();
    };
    let both = async { tokio::join!(request, store).0 };
    tokio::time::timeout(Duration::from_secs(20), both)
        .await
        .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a failed step must abort the test"
)]
async fn live_sessions(pool: &PgPool, account: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM admin_sessions WHERE account_id = $1 AND revoked_at IS NULL",
    )
    .bind(account)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test]
async fn a_password_change_also_ends_a_session_made_while_it_waited(pool: PgPool) {
    // BR8, L008
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_admin("a@example.com", false, &[]).await;
    let token = app.session_token(account).await;
    let body =
        json!({ "current_password": ADMIN_PASSWORD, "new_password": "a brand new password" });

    let change = app.post_json("/admin/me/password", Some(&token), &body);
    let res = with_a_sign_in_meanwhile(&pool, account, change).await;

    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        live_sessions(&pool, account).await,
        1,
        "only the caller stays"
    );
}

#[sqlx::test]
async fn an_operator_action_also_ends_a_session_made_while_it_waited(pool: PgPool) {
    // admin-accounts BR4, L008
    let app = TestApp::new(pool.clone()).await;
    let root = app.admin_token("root@example.com", true, &[]).await;
    let mut answers = Vec::new();

    for action in ["sessions/revoke", "password-reset", "mfa-reset", "suspend"] {
        let email = format!("{}@example.com", action.replace('/', "-"));
        let account = app.seed_admin(&email, false, &[]).await;
        let mut body = json!({ "reason": "needed for the audit" });
        if action == "password-reset" {
            body["password"] = json!("a long temporary password");
        }
        let uri = format!("/admin/accounts/{account}/{action}");
        let request = app.post_json(&uri, Some(&root), &body);
        let res = with_a_sign_in_meanwhile(&pool, account, request).await;
        answers.push((action, res.status(), live_sessions(&pool, account).await));
    }

    let expected = ["sessions/revoke", "password-reset", "mfa-reset", "suspend"]
        .map(|action| (action, StatusCode::OK, 0));
    assert_eq!(answers, expected);
}
