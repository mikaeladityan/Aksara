//! The admin auth endpoints through the real router: login, logout, `/admin/me`, password change,
//! and the session list (AC1 to AC5, AB2, AB6, AB7, AB16).

use crate::common::{ADMIN_PASSWORD, BFF_SECRET, BrokenStore, TestApp, body_json};
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a bad request must abort the test"
)]
/// A login request. `client_ip` and `secret` are the headers the admin BFF sends.
fn login_request(
    email: &str,
    password: &str,
    client_ip: Option<&str>,
    secret: Option<&str>,
) -> Request<Body> {
    let mut request = Request::builder()
        .method(Method::POST)
        .uri("/admin/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::USER_AGENT, "Mozilla/5.0 test");
    if let Some(ip) = client_ip {
        request = request.header("x-client-ip", ip);
    }
    if let Some(secret) = secret {
        request = request.header("x-bff-secret", secret);
    }
    request
        .body(Body::from(
            json!({ "email": email, "password": password }).to_string(),
        ))
        .unwrap()
}

/// Both steps of a sign-in. The first answer that is not `mfa_required` ends it.
async fn login(app: &TestApp, email: &str, password: &str) -> (StatusCode, Value) {
    let res = app
        .send(login_request(
            email,
            password,
            Some("203.0.113.9"),
            Some(BFF_SECRET),
        ))
        .await;
    let status = res.status();
    let body = body_json(res).await;
    if body["status"] != "mfa_required" {
        return (status, body);
    }
    let code = app.recovery_code(email).await;
    let res = app
        .post_json(
            "/admin/auth/mfa",
            None,
            &json!({ "challenge_token": body["challenge_token"], "code": code }),
        )
        .await;
    (res.status(), body_json(res).await)
}

#[sqlx::test]
async fn login_returns_a_token_that_opens_me(pool: PgPool) {
    // AC1, AC2
    let app = TestApp::new(pool).await;
    app.seed_admin("a@example.com", false, &["m_one:read"])
        .await;

    let (status, body) = login(&app, "a@example.com", ADMIN_PASSWORD).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["token"].as_str().unwrap();
    assert!(token.starts_with("v4.local."));
    assert!(body["expires_at"].as_str().is_some());
    let me = app.get("/admin/me", Some(token)).await;
    assert_eq!(me.status(), StatusCode::OK);
    let me = body_json(me).await;
    assert_eq!(me["email"], "a@example.com");
    assert_eq!(me["name"], "Test Admin");
    assert_eq!(me["position"]["name"], "Operator");
    assert!(
        me["division"]["name"]
            .as_str()
            .unwrap()
            .starts_with("Division of")
    );
    // The registry has no key yet (plan N7), so the list is empty; raw keys are not shown.
    assert_eq!(me["permissions"], json!([]));
}

#[sqlx::test]
async fn unknown_email_and_wrong_password_get_the_same_401(pool: PgPool) {
    // AB2
    let app = TestApp::new(pool).await;
    app.seed_admin("a@example.com", false, &[]).await;

    let unknown = login(&app, "nobody@example.com", "whatever").await;
    let wrong = login(&app, "a@example.com", "not the password").await;

    assert_eq!(unknown.0, StatusCode::UNAUTHORIZED);
    assert_eq!(unknown, wrong);
    assert_eq!(unknown.1["code"], "invalid_credentials");
}

#[sqlx::test]
async fn login_validates_the_body_and_bounds_its_size(pool: PgPool) {
    // AB7
    let app = TestApp::new(pool).await;
    let long_password = "x".repeat(129);

    let too_long = login(&app, "a@example.com", &long_password).await;
    let empty = login(&app, "a@example.com", "").await;
    // A body of exactly 8192 bytes passes the route limit; 8193 does not (S06).
    let padded = |total: usize| {
        let base = json!({ "email": "a@example.com", "password": "x" }).to_string();
        format!("{base}{}", " ".repeat(total - base.len()))
    };
    let send = |body: String| {
        Request::builder()
            .method(Method::POST)
            .uri("/admin/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap()
    };
    let at_limit = app.send(send(padded(8192))).await.status();
    let over_limit = app.send(send(padded(8193))).await;

    assert_eq!(too_long.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(empty.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(at_limit, StatusCode::UNAUTHORIZED);
    assert_eq!(over_limit.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(body_json(over_limit).await["code"], "payload_too_large");
}

#[sqlx::test]
async fn the_twenty_first_login_from_one_client_ip_is_429(pool: PgPool) {
    // BR5, with the BFF secret: the header decides the bucket.
    let app = TestApp::new(pool).await;
    for _ in 0..20 {
        let res = app
            .send(login_request(
                "nobody@example.com",
                "x",
                Some("203.0.113.50"),
                Some(BFF_SECRET),
            ))
            .await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    let blocked = app
        .send(login_request(
            "nobody@example.com",
            "x",
            Some("203.0.113.50"),
            Some(BFF_SECRET),
        ))
        .await;
    let other_ip = app
        .send(login_request(
            "nobody@example.com",
            "x",
            Some("203.0.113.51"),
            Some(BFF_SECRET),
        ))
        .await;

    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(blocked.headers().get(header::RETRY_AFTER).is_some());
    assert_eq!(other_ip.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn a_client_ip_header_without_the_bff_secret_is_ignored(pool: PgPool) {
    // AB6: a spoofed header cannot choose a fresh bucket. Without the secret, or with a wrong one,
    // every request counts in the socket bucket.
    let app = TestApp::new(pool).await;
    for i in 0..20 {
        let ip = format!("198.51.100.{i}");
        let secret = if i % 2 == 0 {
            None
        } else {
            Some("wrong-secret-wrong-secret-wrong-secret")
        };
        let res = app
            .send(login_request("nobody@example.com", "x", Some(&ip), secret))
            .await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    let blocked = app
        .send(login_request(
            "nobody@example.com",
            "x",
            Some("198.51.100.99"),
            None,
        ))
        .await;

    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[sqlx::test]
async fn login_fails_closed_when_the_limit_store_is_down(pool: PgPool) {
    // Plan N5
    let app = TestApp::with_limiter(pool, Arc::new(BrokenStore)).await;
    app.seed_admin("a@example.com", false, &[]).await;

    let (status, body) = login(&app, "a@example.com", ADMIN_PASSWORD).await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(app.count("SELECT count(*) FROM admin_sessions").await, 0);
}

#[sqlx::test]
async fn logout_ends_the_session_at_once(pool: PgPool) {
    // AC4
    let app = TestApp::new(pool).await;
    app.seed_admin("a@example.com", false, &[]).await;
    let (_, body) = login(&app, "a@example.com", ADMIN_PASSWORD).await;
    let token = body["token"].as_str().unwrap().to_owned();

    let out = app
        .post_json("/admin/auth/logout", Some(&token), &json!({}))
        .await;
    let after = app.get("/admin/me", Some(&token)).await;

    assert_eq!(out.status(), StatusCode::NO_CONTENT);
    assert_eq!(after.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn a_password_change_keeps_this_session_and_ends_the_others(pool: PgPool) {
    // AC5
    let app = TestApp::new(pool).await;
    app.seed_admin("a@example.com", false, &[]).await;
    let first = login(&app, "a@example.com", ADMIN_PASSWORD).await.1["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let second = login(&app, "a@example.com", ADMIN_PASSWORD).await.1["token"]
        .as_str()
        .unwrap()
        .to_owned();

    let wrong = app
        .post_json(
            "/admin/me/password",
            Some(&first),
            &json!({ "current_password": "nope", "new_password": "a brand new password" }),
        )
        .await;
    let short = app
        .post_json(
            "/admin/me/password",
            Some(&first),
            &json!({ "current_password": ADMIN_PASSWORD, "new_password": "short" }),
        )
        .await;
    let ok = app
        .post_json(
            "/admin/me/password",
            Some(&first),
            &json!({ "current_password": ADMIN_PASSWORD, "new_password": "a brand new password" }),
        )
        .await;

    assert_eq!(wrong.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body_json(wrong).await["details"][0]["path"],
        "current_password"
    );
    assert_eq!(short.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(ok.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        app.get("/admin/me", Some(&first)).await.status(),
        StatusCode::OK
    );
    assert_eq!(
        app.get("/admin/me", Some(&second)).await.status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        login(&app, "a@example.com", ADMIN_PASSWORD).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        login(&app, "a@example.com", "a brand new password").await.0,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn the_password_route_also_has_the_8_kib_body_limit(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = app.admin_token("a@example.com", false, &[]).await;
    let padded = |total: usize| {
        let base =
            json!({ "current_password": "x", "new_password": "a brand new password" }).to_string();
        format!("{base}{}", " ".repeat(total - base.len()))
    };
    let send = |body: String| {
        Request::builder()
            .method(Method::POST)
            .uri("/admin/me/password")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::from(body))
            .unwrap()
    };

    let at_limit = app.send(send(padded(8192))).await.status();
    let over_limit = app.send(send(padded(8193))).await.status();

    assert_eq!(at_limit, StatusCode::UNPROCESSABLE_ENTITY); // wrong current password, not 413
    assert_eq!(over_limit, StatusCode::PAYLOAD_TOO_LARGE);
}

#[sqlx::test]
async fn sessions_list_marks_the_current_one_and_a_foreign_id_is_404(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.seed_admin("a@example.com", false, &[]).await;
    app.seed_admin("b@example.com", false, &[]).await;
    let mine = login(&app, "a@example.com", ADMIN_PASSWORD).await.1["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let other = login(&app, "a@example.com", ADMIN_PASSWORD).await.1["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let theirs = login(&app, "b@example.com", ADMIN_PASSWORD).await.1["token"]
        .as_str()
        .unwrap()
        .to_owned();

    let list = body_json(app.get("/admin/me/sessions", Some(&mine)).await).await;
    let items = list["items"].as_array().unwrap();
    let other_id = items.iter().find(|s| s["current"] == false).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let their_id = body_json(app.get("/admin/me/sessions", Some(&theirs)).await).await["items"][0]
        ["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let foreign = app
        .delete(&format!("/admin/me/sessions/{their_id}"), Some(&mine))
        .await;
    let revoke = app
        .delete(&format!("/admin/me/sessions/{other_id}"), Some(&mine))
        .await;

    assert_eq!(items.len(), 2);
    assert_eq!(items.iter().filter(|s| s["current"] == true).count(), 1);
    assert_eq!(foreign.status(), StatusCode::NOT_FOUND);
    assert_eq!(revoke.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        app.get("/admin/me", Some(&other)).await.status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        app.get("/admin/me", Some(&theirs)).await.status(),
        StatusCode::OK
    );
}

#[sqlx::test]
async fn every_admin_route_but_login_is_401_without_a_token(pool: PgPool) {
    // T02
    let app = TestApp::new(pool).await;
    let id = uuid::Uuid::now_v7();

    let statuses = [
        app.post_json("/admin/auth/logout", None, &json!({}))
            .await
            .status(),
        app.get("/admin/me", None).await.status(),
        app.post_json(
            "/admin/me/password",
            None,
            &json!({ "current_password": "x", "new_password": "a brand new password" }),
        )
        .await
        .status(),
        app.get("/admin/me/sessions", None).await.status(),
        app.delete(&format!("/admin/me/sessions/{id}"), None)
            .await
            .status(),
    ];

    assert_eq!(statuses, [StatusCode::UNAUTHORIZED; 5]);
}

#[sqlx::test]
async fn responses_with_a_token_or_personal_data_are_never_cached(pool: PgPool) {
    // S03/S24 evidence: the login answer holds the token, `/admin/me` holds the profile.
    let app = TestApp::new(pool).await;
    app.seed_admin("a@example.com", false, &[]).await;
    let login_res = app
        .send(login_request(
            "a@example.com",
            ADMIN_PASSWORD,
            Some("203.0.113.9"),
            Some(BFF_SECRET),
        ))
        .await;
    let login_cache = login_res.headers().get(header::CACHE_CONTROL).cloned();
    let (_, session) = login(&app, "a@example.com", ADMIN_PASSWORD).await;
    let token = session["token"].as_str().unwrap().to_owned();

    let me = app.get("/admin/me", Some(&token)).await;
    let sessions = app.get("/admin/me/sessions", Some(&token)).await;

    assert_eq!(login_cache.unwrap(), "no-store");
    assert_eq!(me.headers().get(header::CACHE_CONTROL).unwrap(), "no-store");
    assert_eq!(
        sessions.headers().get(header::CACHE_CONTROL).unwrap(),
        "no-store"
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a bad request must abort the test"
)]
fn password_request(token: &str, client_ip: Option<&str>, secret: Option<&str>) -> Request<Body> {
    let mut request = Request::builder()
        .method(Method::POST)
        .uri("/admin/me/password")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    if let Some(ip) = client_ip {
        request = request.header("x-client-ip", ip);
    }
    if let Some(secret) = secret {
        request = request.header("x-bff-secret", secret);
    }
    request
        .body(Body::from(
            json!({ "current_password": "wrong", "new_password": "a brand new password" })
                .to_string(),
        ))
        .unwrap()
}

#[sqlx::test]
async fn password_change_attempts_spend_the_client_ip_bucket_with_the_bff_secret(pool: PgPool) {
    // BR15, BR13: the 21st attempt from one client IP is 429 before any hash; another IP is not
    // blocked by the bucket (it meets the account lock instead); without the secret the header is ignored.
    let app = TestApp::new(pool).await;
    let token = app.admin_token("a@example.com", false, &[]).await;
    for _ in 0..20 {
        let res = app
            .send(password_request(
                &token,
                Some("203.0.113.60"),
                Some(BFF_SECRET),
            ))
            .await;
        assert_ne!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    let blocked = app
        .send(password_request(
            &token,
            Some("203.0.113.60"),
            Some(BFF_SECRET),
        ))
        .await;
    let spoofed = |ip: &'static str| password_request(&token, Some(ip), None);
    for i in 0..20 {
        let ip = ["198.51.100.1", "198.51.100.2"][i % 2];
        let _ = app.send(spoofed(ip)).await;
    }
    let spoof_blocked = app.send(spoofed("198.51.100.3")).await;

    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(blocked.headers().get(header::RETRY_AFTER).is_some());
    assert_eq!(spoof_blocked.status(), StatusCode::TOO_MANY_REQUESTS);
}

/// Sets the BR2 flag on an `Account`. A Super Admin exists first, so the BR6 trigger passes.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a setup failure must abort the test"
)]
async fn require_password_change(pool: &PgPool, email: &str) {
    sqlx::query("UPDATE admin_accounts SET password_reset_required = true WHERE email = $1")
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a login failure must abort the test"
)]
async fn token_of(app: &TestApp, email: &str) -> String {
    let (status, body) = login(app, email, ADMIN_PASSWORD).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["token"].as_str().unwrap().to_owned()
}

#[sqlx::test]
async fn a_reset_account_can_only_change_its_password(pool: PgPool) {
    // AB7, BR2: login is public, three routes stay open, every other route is 403.
    let app = TestApp::new(pool.clone()).await;
    app.seed_admin("root@example.com", true, &[]).await;
    app.seed_admin("reset@example.com", false, &[]).await;
    require_password_change(&pool, "reset@example.com").await;

    let token = token_of(&app, "reset@example.com").await;
    let me = app.get("/admin/me", Some(&token)).await;
    let sessions = app.get("/admin/me/sessions", Some(&token)).await;
    let revoke = app
        .delete(
            &format!("/admin/me/sessions/{}", uuid::Uuid::now_v7()),
            Some(&token),
        )
        .await;
    let change = app
        .post_json(
            "/admin/me/password",
            Some(&token),
            &json!({ "current_password": ADMIN_PASSWORD, "new_password": "a brand new password" }),
        )
        .await;
    assert_eq!(change.status(), StatusCode::NO_CONTENT);

    assert_eq!(me.status(), StatusCode::OK);
    assert_eq!(body_json(me).await["password_reset_required"], true);
    for blocked in [sessions, revoke] {
        assert_eq!(blocked.status(), StatusCode::FORBIDDEN);
        assert_eq!(body_json(blocked).await["code"], "password_change_required");
    }
}

#[sqlx::test]
async fn logout_stays_open_while_the_flag_is_set(pool: PgPool) {
    // BR2: the third open route.
    let app = TestApp::new(pool.clone()).await;
    app.seed_admin("root@example.com", true, &[]).await;
    app.seed_admin("reset@example.com", false, &[]).await;
    require_password_change(&pool, "reset@example.com").await;
    let token = token_of(&app, "reset@example.com").await;

    let logout = app
        .post_json("/admin/auth/logout", Some(&token), &json!({}))
        .await;

    assert_eq!(logout.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn the_flag_clears_after_the_password_change(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    app.seed_admin("root@example.com", true, &[]).await;
    app.seed_admin("reset@example.com", false, &[]).await;
    require_password_change(&pool, "reset@example.com").await;
    let token = token_of(&app, "reset@example.com").await;
    let change = app
        .post_json(
            "/admin/me/password",
            Some(&token),
            &json!({ "current_password": ADMIN_PASSWORD, "new_password": "a brand new password" }),
        )
        .await;
    assert_eq!(change.status(), StatusCode::NO_CONTENT);

    let flag: bool = sqlx::query_scalar(
        "SELECT password_reset_required FROM admin_accounts WHERE email = 'reset@example.com'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let (status, body) = login(&app, "reset@example.com", "a brand new password").await;
    let fresh = body["token"].as_str().unwrap();
    let sessions = app.get("/admin/me/sessions", Some(fresh)).await;

    assert!(!flag);
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sessions.status(), StatusCode::OK);
}

#[sqlx::test]
async fn me_reports_all_permissions_of_the_role(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let root = app.admin_token("root@example.com", true, &[]).await;
    let plain = app.admin_token("plain@example.com", false, &[]).await;

    let root_me = body_json(app.get("/admin/me", Some(&root)).await).await;
    let plain_me = body_json(app.get("/admin/me", Some(&plain)).await).await;

    assert_eq!(root_me["all_permissions"], true);
    assert_eq!(root_me["password_reset_required"], false);
    assert_eq!(plain_me["all_permissions"], false);
}
