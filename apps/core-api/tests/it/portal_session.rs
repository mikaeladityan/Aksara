//! Portal sign-in, sessions, and the own password through the real router (AC5 to AC8, AC20, AC21,
//! AB2, AB7, AB13).

// clippy's allow-unwrap-in-tests covers #[test] fns, not these helpers.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a setup failure must abort the test"
)]

use std::sync::Arc;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

use crate::common::{ADMIN_PASSWORD, BrokenStore, PORTAL_BFF_SECRET, TestApp, body_json};

const NEW_PASSWORD: &str = "a new and rather long passphrase";

/// A request as the Portal BFF sends it: its secret, the client IP, and the user agent.
fn bff_post(uri: &str, token: Option<&str>, ip: &str, body: &Value) -> Request<Body> {
    let mut request = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::USER_AGENT, "Mozilla/5.0 test")
        .header("x-client-ip", ip)
        .header("x-bff-secret", PORTAL_BFF_SECRET);
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    request.body(Body::from(body.to_string())).unwrap()
}

async fn login(app: &TestApp, email: &str, password: &str) -> Response {
    let body = json!({ "email": email, "password": password });
    app.send(bff_post("/portal/auth/login", None, "203.0.113.9", &body))
        .await
}

async fn sign_in(app: &TestApp, email: &str) -> String {
    let res = login(app, email, ADMIN_PASSWORD).await;
    assert_eq!(res.status(), StatusCode::OK);
    body_json(res).await["token"].as_str().unwrap().to_owned()
}

async fn me_status(app: &TestApp, token: &str) -> StatusCode {
    app.get("/portal/me", Some(token)).await.status()
}

/// Sets the time columns of the only sessions of this account. A CHECK keeps their order.
async fn age_sessions(pool: &PgPool, account: Uuid, created: &str, seen: &str, expires: &str) {
    let sql = format!(
        "UPDATE portal_sessions SET created_at = now() - interval '{created}',
                last_seen_at = now() - interval '{seen}', expires_at = now() + interval '{expires}'
          WHERE account_id = '{account}'"
    );
    sqlx::raw_sql(AssertSqlSafe(sql))
        .execute(pool)
        .await
        .unwrap();
}

async fn actions(pool: &PgPool, account: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT action FROM audit_logs WHERE actor_id = $1 ORDER BY id")
        .bind(account)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn a_login_opens_me_and_logout_ends_it(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account("budi@example.test", true).await;

    let res = login(&app, " Budi@Example.test ", ADMIN_PASSWORD).await;

    assert_eq!(res.status(), StatusCode::OK);
    let body = body_json(res).await;
    let token = body["token"].as_str().unwrap().to_owned();
    assert!(token.starts_with("v4.local."));
    assert!(body["expires_at"].is_string());
    let me = body_json(app.get("/portal/me", Some(&token)).await).await;
    assert_eq!(me["email"], "budi@example.test");
    assert_eq!(me["name"], "Budi");
    assert_eq!(me["has_password"], true);
    assert_eq!(me["google_linked"], false);

    let out = app
        .post_json("/portal/auth/logout", Some(&token), &json!({}))
        .await;

    assert_eq!(out.status(), StatusCode::NO_CONTENT);
    assert_eq!(me_status(&app, &token).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        actions(&pool, account).await,
        ["portal_auth.login", "portal_auth.logout"]
    );
}

#[sqlx::test]
async fn every_refused_sign_in_gets_the_same_answer(pool: PgPool) {
    // AB2, BR7
    let app = TestApp::new(pool).await;
    app.seed_portal_account("budi@example.test", true).await;
    app.seed_portal_account("google@example.test", false).await;

    let mut answers = Vec::new();
    for (email, password) in [
        ("nobody@example.test", ADMIN_PASSWORD),
        ("budi@example.test", "not the password"),
        ("google@example.test", ADMIN_PASSWORD),
    ] {
        let res = login(&app, email, password).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{email}");
        answers.push(body_json(res).await);
    }

    assert_eq!(answers[0]["code"], "invalid_credentials");
    assert_eq!(answers[0], answers[1]);
    assert_eq!(answers[0], answers[2]);
}

#[sqlx::test]
async fn five_wrong_passwords_lock_the_account_for_fifteen_minutes(pool: PgPool) {
    // AC5, BR7, BR8
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account("budi@example.test", true).await;
    for _ in 0..5 {
        let res = login(&app, "budi@example.test", "not the password").await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    sqlx::query("UPDATE portal_accounts SET locked_until = now() + interval '1 minute'")
        .execute(&pool)
        .await
        .unwrap();
    let locked = login(&app, "budi@example.test", ADMIN_PASSWORD).await;
    assert_eq!(locked.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(body_json(locked).await["code"], "invalid_credentials");

    sqlx::query("UPDATE portal_accounts SET locked_until = now() - interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        login(&app, "budi@example.test", ADMIN_PASSWORD)
            .await
            .status(),
        StatusCode::OK
    );
    assert!(
        actions(&pool, account)
            .await
            .contains(&"portal_auth.locked".to_owned())
    );
}

#[sqlx::test]
async fn the_lock_lasts_fifteen_minutes(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.seed_portal_account("budi@example.test", true).await;
    for _ in 0..5 {
        login(&app, "budi@example.test", "not the password").await;
    }

    let seconds: f64 = sqlx::query_scalar(
        "SELECT EXTRACT(EPOCH FROM locked_until - now())::float8 FROM portal_accounts",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert!((890.0..=900.0).contains(&seconds), "{seconds}");
}

#[sqlx::test]
async fn a_session_ends_after_twelve_hours_without_activity(pool: PgPool) {
    // AC6, BR9
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account("budi@example.test", true).await;
    let token = app.portal_token(account).await;

    age_sessions(&pool, account, "1 day", "11 hours 59 minutes", "1 day").await;
    assert_eq!(me_status(&app, &token).await, StatusCode::OK);
    age_sessions(&pool, account, "1 day", "12 hours 1 minute", "1 day").await;

    assert_eq!(me_status(&app, &token).await, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn a_new_session_ends_after_seven_days(pool: PgPool) {
    // AC7, BR9
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account("budi@example.test", true).await;
    let token = sign_in(&app, "budi@example.test").await;

    let days: f64 = sqlx::query_scalar(
        "SELECT EXTRACT(EPOCH FROM expires_at - created_at)::float8 / 86400 FROM portal_sessions",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!((6.99..=7.01).contains(&days), "{days}");
    age_sessions(&pool, account, "7 days", "1 minute", "-1 second").await;

    assert_eq!(me_status(&app, &token).await, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn the_eleventh_session_ends_the_oldest(pool: PgPool) {
    // AC8, BR10, S02
    let app = TestApp::new(pool.clone()).await;
    app.seed_portal_account("budi@example.test", true).await;
    let oldest = sign_in(&app, "budi@example.test").await;
    let second = sign_in(&app, "budi@example.test").await;
    for _ in 0..8 {
        sign_in(&app, "budi@example.test").await;
    }
    assert_eq!(me_status(&app, &oldest).await, StatusCode::OK);

    let newest = sign_in(&app, "budi@example.test").await;

    assert_eq!(me_status(&app, &oldest).await, StatusCode::UNAUTHORIZED);
    assert_eq!(me_status(&app, &second).await, StatusCode::OK);
    let list = body_json(app.get("/portal/me/sessions", Some(&newest)).await).await;
    assert_eq!(list["items"].as_array().unwrap().len(), 10);
    // One row per sign-in. Only the one that ended a session names it.
    let rows: Vec<Value> = sqlx::query_scalar(
        "SELECT payload FROM audit_logs WHERE action = 'portal_auth.login' ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 11);
    assert!(
        rows[..10]
            .iter()
            .all(|row| row.get("ended_session_ids").is_none()),
        "{rows:?}"
    );
    let ended: Uuid =
        sqlx::query_scalar("SELECT id FROM portal_sessions WHERE revoked_at IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(rows[10]["ended_session_ids"], json!([ended]));
}

#[sqlx::test]
async fn the_101st_attempt_of_one_address_waits(pool: PgPool) {
    // AC20, BR22
    let app = TestApp::new(pool).await;
    let attempt = |ip: &str| {
        let body = json!({ "email": "nobody@example.test", "password": "x" });
        bff_post("/portal/auth/login", None, ip, &body)
    };
    for _ in 0..100 {
        let res = app.send(attempt("203.0.113.1")).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    let blocked = app.send(attempt("203.0.113.1")).await;

    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(blocked.headers().contains_key(header::RETRY_AFTER));
    let other = app.send(attempt("203.0.113.2")).await;
    assert_eq!(other.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn a_broken_limit_store_closes_the_sign_in(pool: PgPool) {
    let app = TestApp::with_limiter(pool, Arc::new(BrokenStore)).await;
    app.seed_portal_account("budi@example.test", true).await;

    let res = login(&app, "budi@example.test", ADMIN_PASSWORD).await;

    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[sqlx::test]
async fn the_login_body_is_checked_and_bounded(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let unknown_field = app
        .send(bff_post(
            "/portal/auth/login",
            None,
            "203.0.113.1",
            &json!({ "email": "a@b.co", "password": "x", "role": "admin" }),
        ))
        .await;
    let too_long = login(&app, "a@example.test", &"x".repeat(129)).await;
    let big = login(&app, "a@example.test", &"x".repeat(9_000)).await;

    assert_eq!(unknown_field.status(), StatusCode::BAD_REQUEST);
    assert_eq!(too_long.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(big.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[sqlx::test]
async fn a_token_of_the_other_identity_is_refused(pool: PgPool) {
    // AB7, S20
    let app = TestApp::new(pool).await;
    let account = app.seed_portal_account("budi@example.test", true).await;
    let portal = app.portal_token(account).await;
    let admin = app.admin_token("admin@example.test", true, &[]).await;

    assert_eq!(me_status(&app, &admin).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        app.get("/admin/me", Some(&portal)).await.status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(me_status(&app, "garbage").await, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn every_own_account_route_needs_a_session(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let body = json!({ "current_password": "x", "new_password": NEW_PASSWORD });
    let id = Uuid::now_v7();

    for status in [
        app.get("/portal/me", None).await.status(),
        app.get("/portal/me/sessions", None).await.status(),
        app.delete(&format!("/portal/me/sessions/{id}"), None)
            .await
            .status(),
        app.post_json("/portal/auth/logout", None, &json!({}))
            .await
            .status(),
        app.post_json("/portal/me/password", None, &body)
            .await
            .status(),
    ] {
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[sqlx::test]
async fn a_person_sees_and_ends_only_the_own_sessions(pool: PgPool) {
    // AB13, S05
    let app = TestApp::new(pool.clone()).await;
    let budi = app.seed_portal_account("budi@example.test", true).await;
    let sari = app.seed_portal_account("sari@example.test", true).await;
    let budi_token = app.portal_token(budi).await;
    let sari_token = app.portal_token(sari).await;
    let sari_session: Uuid =
        sqlx::query_scalar("SELECT id FROM portal_sessions WHERE account_id = $1")
            .bind(sari)
            .fetch_one(&pool)
            .await
            .unwrap();

    let list = body_json(app.get("/portal/me/sessions", Some(&budi_token)).await).await;
    let foreign = app
        .delete(
            &format!("/portal/me/sessions/{sari_session}"),
            Some(&budi_token),
        )
        .await;

    let ids: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), 1);
    assert_ne!(ids[0], sari_session.to_string());
    assert_eq!(list["items"][0]["current"], true);
    assert_eq!(foreign.status(), StatusCode::NOT_FOUND);
    assert_eq!(me_status(&app, &sari_token).await, StatusCode::OK);

    let own = app
        .delete(
            &format!("/portal/me/sessions/{}", ids[0]),
            Some(&budi_token),
        )
        .await;
    assert_eq!(own.status(), StatusCode::NO_CONTENT);
    assert_eq!(me_status(&app, &budi_token).await, StatusCode::UNAUTHORIZED);
}

fn change(token: &str, current: &str, new: &str) -> Request<Body> {
    let body = json!({ "current_password": current, "new_password": new });
    bff_post("/portal/me/password", Some(token), "203.0.113.9", &body)
}

#[sqlx::test]
async fn a_password_change_ends_every_other_session(pool: PgPool) {
    // AC21, BR23
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account("budi@example.test", true).await;
    let here = app.portal_token(account).await;
    let there = app.portal_token(account).await;

    let res = app.send(change(&here, ADMIN_PASSWORD, NEW_PASSWORD)).await;

    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert_eq!(me_status(&app, &here).await, StatusCode::OK);
    assert_eq!(me_status(&app, &there).await, StatusCode::UNAUTHORIZED);
    assert_eq!(
        login(&app, "budi@example.test", NEW_PASSWORD)
            .await
            .status(),
        StatusCode::OK
    );
    assert!(
        actions(&pool, account)
            .await
            .contains(&"portal_auth.password_change".to_owned())
    );
}

#[sqlx::test]
async fn a_refused_password_change_names_its_reason(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let account = app.seed_portal_account("budi@example.test", true).await;
    let google = app.seed_portal_account("google@example.test", false).await;
    let token = app.portal_token(account).await;
    let google_token = app.portal_token(google).await;

    for (current, new, field, code) in [
        (
            "not the password",
            NEW_PASSWORD,
            "current_password",
            "wrong_password",
        ),
        (
            ADMIN_PASSWORD,
            ADMIN_PASSWORD,
            "new_password",
            "same_password",
        ),
        (
            ADMIN_PASSWORD,
            "password1234",
            "new_password",
            "password_too_common",
        ),
    ] {
        let res = app.send(change(&token, current, new)).await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{code}");
        let body = body_json(res).await;
        assert_eq!(body["details"][0]["path"], field);
        assert_eq!(body["details"][0]["code"], code);
    }
    let res = app
        .send(change(&google_token, ADMIN_PASSWORD, NEW_PASSWORD))
        .await;

    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(body_json(res).await["code"], "no_password");
}

#[sqlx::test]
async fn wrong_current_passwords_lock_the_account(pool: PgPool) {
    // BR23, BR8
    let app = TestApp::new(pool).await;
    let account = app.seed_portal_account("budi@example.test", true).await;
    let token = app.portal_token(account).await;
    for _ in 0..4 {
        let res = app
            .send(change(&token, "not the password", NEW_PASSWORD))
            .await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    let fifth = app
        .send(change(&token, "not the password", NEW_PASSWORD))
        .await;
    let right = app.send(change(&token, ADMIN_PASSWORD, NEW_PASSWORD)).await;

    assert_eq!(fifth.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(right.status(), StatusCode::TOO_MANY_REQUESTS);
}
