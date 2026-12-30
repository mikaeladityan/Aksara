//! The session check on `/admin/*`, through the real router (S20, S25).

use crate::common::{TestApp, body_json};
use axum::http::StatusCode;
use sqlx::PgPool;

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
