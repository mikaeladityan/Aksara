//! The second factor through the real router: enrollment, the code step, the reset by another admin
//! (AC14, AC15, AB22, BR26 to BR33).

use crate::common::{ADMIN_PASSWORD, ADMIN_TOTP_SECRET, BFF_SECRET, TestApp, body_json};
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use totp_rs::{Builder, Secret};
use uuid::Uuid;

/// The code that an authenticator app shows, `steps` of 30 s from now.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a bad secret must abort the test"
)]
fn app_code(secret: &str, steps: i64) -> String {
    let time = time::OffsetDateTime::now_utc().unix_timestamp() + steps * 30;
    Builder::new()
        .with_secret(Secret::try_from_base32(secret).unwrap())
        .build()
        .unwrap()
        .generate(u64::try_from(time).unwrap())
        .to_string()
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a bad request must abort the test"
)]
async fn bff_post(app: &TestApp, uri: &str, body: &Value) -> Response {
    let request = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-client-ip", "203.0.113.9")
        .header("x-bff-secret", BFF_SECRET)
        .body(Body::from(body.to_string()))
        .unwrap();
    app.send(request).await
}

async fn password_step(app: &TestApp, email: &str, password: &str) -> Value {
    let res = bff_post(
        app,
        "/admin/auth/login",
        &json!({ "email": email, "password": password }),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    body_json(res).await
}

async fn code_step(app: &TestApp, challenge: &Value, code: &str) -> Response {
    bff_post(
        app,
        "/admin/auth/mfa",
        &json!({ "challenge_token": challenge["challenge_token"], "code": code }),
    )
    .await
}

async fn code_of(res: Response) -> (StatusCode, Value) {
    let status = res.status();
    (status, body_json(res).await["code"].clone())
}

#[sqlx::test]
async fn a_right_password_gives_a_challenge_and_the_code_gives_the_session(pool: PgPool) {
    // AB22: no answer of the first step opens a route.
    let app = TestApp::new(pool).await;
    app.seed_admin("a@example.com", false, &[]).await;

    let first = password_step(&app, "a@example.com", ADMIN_PASSWORD).await;
    assert_eq!(first["status"], "mfa_required", "{first}");
    assert!(first["token"].is_null());
    let as_session = app
        .get("/admin/me", first["challenge_token"].as_str())
        .await
        .status();
    assert_eq!(as_session, StatusCode::UNAUTHORIZED);

    let wrong = code_of(code_step(&app, &first, "not-a-code").await).await;
    let res = code_step(&app, &first, &app_code(ADMIN_TOTP_SECRET, 0)).await;
    let cache = res.headers().get(header::CACHE_CONTROL).cloned();
    let session = body_json(res).await;

    assert_eq!(wrong, (StatusCode::UNAUTHORIZED, json!("invalid_code")));
    assert_eq!(cache.unwrap(), "no-store");
    let me = app.get("/admin/me", session["token"].as_str()).await;
    assert_eq!(me.status(), StatusCode::OK);
    assert_eq!(body_json(me).await["mfa_enrolled"], true);
    let used = code_of(code_step(&app, &first, &app_code(ADMIN_TOTP_SECRET, 0)).await).await;
    assert_eq!(used, (StatusCode::UNAUTHORIZED, json!("invalid_code")));
    let forged = code_of(code_step(&app, &json!({ "challenge_token": "x" }), "000000").await).await;
    assert_eq!(
        forged,
        (StatusCode::UNAUTHORIZED, json!("challenge_expired"))
    );
}

#[sqlx::test]
async fn an_account_without_mfa_opens_only_the_enrollment(pool: PgPool) {
    // BR26, AC14
    let app = TestApp::new(pool).await;
    app.seed_admin_without_mfa("new@example.com", true, &[])
        .await;
    let first = password_step(&app, "new@example.com", ADMIN_PASSWORD).await;
    assert_eq!(first["status"], "authenticated");
    let token = first["token"].as_str().unwrap();

    for uri in [
        "/admin/me/sessions",
        "/admin/accounts",
        "/admin/roles/options",
        "/admin/permissions",
    ] {
        assert_eq!(
            code_of(app.get(uri, Some(token)).await).await,
            (StatusCode::FORBIDDEN, json!("mfa_enrollment_required")),
            "{uri}"
        );
    }
    let renew = app
        .post_json(
            "/admin/me/mfa/recovery-codes",
            Some(token),
            &json!({ "code": "000000" }),
        )
        .await;
    assert_eq!(code_of(renew).await.0, StatusCode::FORBIDDEN);
    let me = body_json(app.get("/admin/me", Some(token)).await).await;
    assert_eq!(me["mfa_enrolled"], false);

    let enrollment = body_json(
        app.post_json("/admin/me/mfa/enrollment", Some(token), &json!({}))
            .await,
    )
    .await;
    let secret = enrollment["secret"].as_str().unwrap();
    let uri = enrollment["otpauth_uri"].as_str().unwrap();
    assert!(uri.starts_with("otpauth://totp/Aksara"), "{uri}");
    let wrong = app
        .post_json(
            "/admin/me/mfa/confirm",
            Some(token),
            &json!({ "code": "not-a-code" }),
        )
        .await;
    assert_eq!(wrong.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_json(wrong).await["details"][0]["path"], "code");
    let confirm = app
        .post_json(
            "/admin/me/mfa/confirm",
            Some(token),
            &json!({ "code": app_code(secret, 0) }),
        )
        .await;
    assert_eq!(confirm.status(), StatusCode::OK);
    let codes = body_json(confirm).await;
    assert_eq!(codes["recovery_codes"].as_array().unwrap().len(), 10);

    assert_eq!(
        app.get("/admin/accounts", Some(token)).await.status(),
        StatusCode::OK
    );
    let second = app
        .post_json("/admin/me/mfa/enrollment", Some(token), &json!({}))
        .await;
    assert_eq!(
        code_of(second).await,
        (StatusCode::CONFLICT, json!("mfa_already_enrolled"))
    );
}

#[sqlx::test]
async fn the_password_change_comes_before_the_enrollment(pool: PgPool) {
    // BR26
    let app = TestApp::new(pool.clone()).await;
    app.seed_admin("root@example.com", true, &[]).await;
    app.seed_admin_without_mfa("new@example.com", false, &[])
        .await;
    sqlx::query("UPDATE admin_accounts SET password_reset_required = true WHERE email = $1")
        .bind("new@example.com")
        .execute(&pool)
        .await
        .unwrap();
    let first = password_step(&app, "new@example.com", ADMIN_PASSWORD).await;
    let token = first["token"].as_str().unwrap();

    let early = app
        .post_json("/admin/me/mfa/enrollment", Some(token), &json!({}))
        .await;
    let change = app
        .post_json(
            "/admin/me/password",
            Some(token),
            &json!({ "current_password": ADMIN_PASSWORD, "new_password": "a brand new password" }),
        )
        .await;
    let late = app
        .post_json("/admin/me/mfa/enrollment", Some(token), &json!({}))
        .await;

    assert_eq!(
        code_of(early).await,
        (StatusCode::FORBIDDEN, json!("password_change_required"))
    );
    assert_eq!(change.status(), StatusCode::NO_CONTENT);
    assert_eq!(late.status(), StatusCode::OK);
}

#[sqlx::test]
async fn a_temporary_password_does_not_skip_the_code(pool: PgPool) {
    // AC15
    let app = TestApp::new(pool).await;
    let root = app.admin_token("root@example.com", true, &[]).await;
    let target = app.seed_admin("a@example.com", false, &[]).await;
    let reset = app
        .post_json(
            &format!("/admin/accounts/{target}/password-reset"),
            Some(&root),
            &json!({ "password": "a long temporary password", "reason": "forgot it" }),
        )
        .await;
    assert_eq!(reset.status(), StatusCode::OK);

    let first = password_step(&app, "a@example.com", "a long temporary password").await;
    assert_eq!(first["status"], "mfa_required", "{first}");
    let session = body_json(code_step(&app, &first, &app_code(ADMIN_TOTP_SECRET, 0)).await).await;
    let blocked = app
        .get("/admin/me/sessions", session["token"].as_str())
        .await;

    assert_eq!(
        code_of(blocked).await,
        (StatusCode::FORBIDDEN, json!("password_change_required"))
    );
}

#[sqlx::test]
async fn an_mfa_reset_ends_the_sessions_and_the_next_sign_in_enrolls_again(pool: PgPool) {
    // BR31
    let app = TestApp::new(pool).await;
    let root = app.admin_token("root@example.com", true, &[]).await;
    let target = app.seed_admin("a@example.com", false, &[]).await;
    let old = app.session_token(target).await;
    let uri = format!("/admin/accounts/{target}/mfa-reset");

    let no_reason = app
        .post_json(&uri, Some(&root), &json!({ "reason": "" }))
        .await;
    assert_eq!(no_reason.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let reset = app
        .post_json(&uri, Some(&root), &json!({ "reason": "lost phone" }))
        .await;

    assert_eq!(reset.status(), StatusCode::OK);
    assert_eq!(body_json(reset).await["mfa_enrolled"], false);
    assert_eq!(
        app.get("/admin/me", Some(&old)).await.status(),
        StatusCode::UNAUTHORIZED
    );
    let next = password_step(&app, "a@example.com", ADMIN_PASSWORD).await;
    assert_eq!(next["status"], "authenticated");
    let unknown = app
        .post_json(
            &format!("/admin/accounts/{}/mfa-reset", Uuid::now_v7()),
            Some(&root),
            &json!({ "reason": "lost phone" }),
        )
        .await;
    assert_eq!(unknown.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn a_common_password_is_a_field_error_on_every_route(pool: PgPool) {
    // AB25 / BR32
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_admin("root@example.com", true, &[]).await;
    let token = app.session_token(account).await;
    let target = app.seed_admin("a@example.com", false, &[]).await;
    let role: Uuid = sqlx::query_scalar("SELECT role_id FROM admin_accounts WHERE id = $1")
        .bind(target)
        .fetch_one(&pool)
        .await
        .unwrap();
    let common = "Password1234";

    let cases = [
        (
            "/admin/me/password".to_owned(),
            json!({ "current_password": ADMIN_PASSWORD, "new_password": common }),
            "new_password",
        ),
        (
            "/admin/accounts".to_owned(),
            json!({ "name": "B", "email": "b@example.com", "password": common, "role_id": role }),
            "password",
        ),
        (
            format!("/admin/accounts/{target}/password-reset"),
            json!({ "password": common, "reason": "forgot it" }),
            "password",
        ),
    ];
    for (uri, body, field) in cases {
        let res = app.post_json(&uri, Some(&token), &body).await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        let detail = body_json(res).await["details"][0].clone();
        assert_eq!(detail["path"], field, "{uri}");
        assert_eq!(detail["code"], "password_too_common", "{uri}");
    }
    assert_eq!(app.count("SELECT count(*) FROM admin_accounts").await, 2);
}

#[sqlx::test]
async fn the_code_routes_need_a_token_and_bound_the_body(pool: PgPool) {
    // T02, S06
    let app = TestApp::new(pool).await;
    let token = app.admin_token("a@example.com", false, &[]).await;
    let code = json!({ "code": "000000" });
    for uri in [
        "/admin/me/mfa/enrollment",
        "/admin/me/mfa/confirm",
        "/admin/me/mfa/recovery-codes",
    ] {
        let status = app.post_json(uri, None, &code).await.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
    }
    let big = json!({ "code": "0".repeat(9000), "challenge_token": "x" });
    for uri in [
        "/admin/auth/mfa",
        "/admin/me/mfa/confirm",
        "/admin/me/mfa/recovery-codes",
    ] {
        let status = app.post_json(uri, Some(&token), &big).await.status();
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{uri}");
    }
}
