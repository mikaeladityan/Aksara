//! Registration and password reset by mail link through the real router (AC1 to AC4, AC9 to AC13,
//! AC19, AC26, AB1 to AB4, AB14 to AB16).

// clippy's allow-unwrap-in-tests covers #[test] fns, not these helpers.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a setup failure must abort the test"
)]

use std::{sync::Arc, time::Duration};

use axum::{
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
    response::Response,
};
use core_api::config::Config;
use futures::future::join_all;
use serde_json::{Value, json};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::common::{
    ADMIN_PASSWORD, BrokenStore, MemoryStore, PORTAL_BFF_SECRET, TestApp, body_json,
};

const NEW_PASSWORD: &str = "a new and rather long passphrase";
const EMAIL: &str = "budi@example.test";
const REGISTRATIONS: &str = "/portal/auth/registrations";
const REGISTRATION_OPEN: &str = "/portal/auth/registrations/open";
const REGISTRATION_CONFIRM: &str = "/portal/auth/registrations/confirm";
const RESETS: &str = "/portal/auth/password-resets";
const RESET_OPEN: &str = "/portal/auth/password-resets/open";
const RESET_CONFIRM: &str = "/portal/auth/password-resets/confirm";

const CONFIRMATION_MAIL: &str = "portal_auth.confirmation_mail";
const ACCOUNT_EXISTS_MAIL: &str = "portal_auth.account_exists_mail";
const RESET_MAIL: &str = "portal_auth.reset_mail";
const CHANGED_MAIL: &str = "portal_auth.password_changed_mail";

fn post_from(uri: &str, ip: &str, body: &Value) -> Request<Body> {
    Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-client-ip", ip)
        .header("x-bff-secret", PORTAL_BFF_SECRET)
        .body(Body::from(body.to_string()))
        .unwrap()
}

async fn post(app: &TestApp, uri: &str, body: Value) -> Response {
    app.send(post_from(uri, "203.0.113.9", &body)).await
}

async fn register(app: &TestApp, email: &str) -> Response {
    post(
        app,
        REGISTRATIONS,
        json!({ "name": "Budi", "email": email }),
    )
    .await
}

async fn ask_reset(app: &TestApp, email: &str) -> Response {
    post(app, RESETS, json!({ "email": email })).await
}

async fn confirm_registration(app: &TestApp, token: &str) -> Response {
    let body = json!({ "token": token, "name": "Budi Santoso", "password": NEW_PASSWORD });
    post(app, REGISTRATION_CONFIRM, body).await
}

async fn confirm_reset(app: &TestApp, token: &str) -> Response {
    let body = json!({ "token": token, "password": NEW_PASSWORD });
    post(app, RESET_CONFIRM, body).await
}

async fn login_status(app: &TestApp, email: &str, password: &str) -> StatusCode {
    let body = json!({ "email": email, "password": password });
    post(app, "/portal/auth/login", body).await.status()
}

/// The token that the confirmation mail of the open registration would hold (T7 sends it).
async fn registration_token(app: &TestApp, email: &str) -> String {
    let id: Uuid = sqlx::query_scalar("SELECT id FROM portal_registrations WHERE email = $1")
        .bind(email)
        .fetch_one(app.pool())
        .await
        .unwrap();
    let now = OffsetDateTime::now_utc();
    app.tokens()
        .issue_registration_link(id, now, now + time::Duration::hours(24))
        .unwrap()
}

/// The token that the reset mail of the account would hold.
async fn reset_token(app: &TestApp, account: Uuid) -> String {
    let id: Uuid =
        sqlx::query_scalar("SELECT id FROM portal_password_resets WHERE account_id = $1")
            .bind(account)
            .fetch_one(app.pool())
            .await
            .unwrap();
    let now = OffsetDateTime::now_utc();
    app.tokens()
        .issue_reset_link(id, now, now + time::Duration::minutes(30))
        .unwrap()
}

/// The payloads of one mail queue, oldest first.
async fn mails(pool: &PgPool, queue: &str) -> Vec<Value> {
    sqlx::query_scalar("SELECT payload FROM outbox_jobs WHERE queue = $1 ORDER BY id")
        .bind(queue)
        .fetch_all(pool)
        .await
        .unwrap()
}

/// Lets the 60 seconds between two mails pass (BR27).
async fn pass_a_minute(pool: &PgPool) {
    sqlx::query(
        "UPDATE portal_mail_requests SET last_sent_at = last_sent_at - interval '61 seconds'",
    )
    .execute(pool)
    .await
    .unwrap();
}

/// All that a caller can compare: status, headers, and body. The request id is random per
/// request, so it is left out.
async fn whole_answer(res: Response) -> (StatusCode, HeaderMap, Vec<u8>) {
    let (mut head, body) = res.into_parts();
    assert!(head.headers.remove("x-request-id").is_some());
    let body = axum::body::to_bytes(body, 1024).await.unwrap();
    (head.status, head.headers, body.to_vec())
}

async fn assert_link_invalid(res: Response) {
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_eq!(body_json(res).await["code"], "link_invalid");
}

async fn audit_count(pool: &PgPool, action: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM audit_logs WHERE action = $1")
        .bind(action)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn a_registration_becomes_an_account_when_the_password_is_saved(pool: PgPool) {
    // AC1, AB1: the account exists only after the step behind the link.
    let app = TestApp::new(pool.clone()).await;

    let res = register(&app, " Budi@Example.test ").await;

    assert_eq!(res.status(), StatusCode::ACCEPTED);
    assert!(
        axum::body::to_bytes(res.into_body(), 1024)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(app.count("SELECT count(*) FROM portal_accounts").await, 0);
    assert_eq!(
        login_status(&app, EMAIL, NEW_PASSWORD).await,
        StatusCode::UNAUTHORIZED
    );
    let sent = mails(&pool, CONFIRMATION_MAIL).await;
    assert_eq!(sent.len(), 1);
    let registration: Uuid = sqlx::query_scalar("SELECT id FROM portal_registrations")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sent[0]["registration_id"], registration.to_string());
    assert!(sent[0]["mail_id"].is_string());
    assert_eq!(sent[0].as_object().unwrap().len(), 2, "ids only (J04)");

    let token = registration_token(&app, EMAIL).await;
    let opened = post(&app, REGISTRATION_OPEN, json!({ "token": token })).await;
    assert_eq!(opened.status(), StatusCode::OK);
    assert_eq!(
        body_json(opened).await,
        json!({ "name": "Budi", "email": EMAIL })
    );

    let saved = confirm_registration(&app, &token).await;

    assert_eq!(saved.status(), StatusCode::NO_CONTENT);
    let name: String = sqlx::query_scalar("SELECT name FROM portal_accounts WHERE email = $1")
        .bind(EMAIL)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(name, "Budi Santoso", "the person corrects the name (BR26)");
    assert_eq!(
        app.count("SELECT count(*) FROM portal_registrations").await,
        0
    );
    assert_eq!(audit_count(&pool, "portal_auth.account_created").await, 1);
    assert_eq!(
        login_status(&app, EMAIL, NEW_PASSWORD).await,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn an_ended_or_forged_link_is_refused(pool: PgPool) {
    // AC2
    let app = TestApp::new(pool.clone()).await;
    register(&app, EMAIL).await;
    let token = registration_token(&app, EMAIL).await;
    sqlx::query(
        "UPDATE portal_registrations SET requested_at = now() - interval '25 hours',
                expires_at = now() - interval '1 hour'",
    )
    .execute(&pool)
    .await
    .unwrap();

    assert_link_invalid(post(&app, REGISTRATION_OPEN, json!({ "token": token })).await).await;
    assert_link_invalid(confirm_registration(&app, &token).await).await;
    assert_link_invalid(confirm_registration(&app, "v4.local.forged").await).await;
    assert_link_invalid(post(&app, RESET_OPEN, json!({ "token": token })).await).await;
    assert_eq!(app.count("SELECT count(*) FROM portal_accounts").await, 0);
}

#[sqlx::test]
async fn a_new_registration_kills_the_older_link(pool: PgPool) {
    // AC3, BR4
    let app = TestApp::new(pool.clone()).await;
    register(&app, EMAIL).await;
    let first = registration_token(&app, EMAIL).await;
    pass_a_minute(&pool).await;

    register(&app, EMAIL).await;
    let second = registration_token(&app, EMAIL).await;

    assert_link_invalid(post(&app, REGISTRATION_OPEN, json!({ "token": first })).await).await;
    assert_link_invalid(confirm_registration(&app, &first).await).await;
    assert_eq!(
        confirm_registration(&app, &second).await.status(),
        StatusCode::NO_CONTENT
    );
}

#[sqlx::test]
async fn a_known_email_gets_the_normal_answer_and_the_account_exists_mail(pool: PgPool) {
    // AC4, BR1, BR5
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;

    let res = register(&app, "BUDI@example.test").await;

    assert_eq!(res.status(), StatusCode::ACCEPTED);
    assert_eq!(app.count("SELECT count(*) FROM portal_accounts").await, 1);
    assert_eq!(
        app.count("SELECT count(*) FROM portal_registrations").await,
        0
    );
    let sent = mails(&pool, ACCOUNT_EXISTS_MAIL).await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["account_id"], account.to_string());
    assert!(mails(&pool, CONFIRMATION_MAIL).await.is_empty());
}

#[sqlx::test]
async fn a_registration_answers_the_same_for_a_known_and_an_unknown_email(pool: PgPool) {
    // BR5, AB2, S15
    let app = TestApp::new(pool).await;
    app.seed_portal_account(EMAIL, true).await;

    let known = whole_answer(register(&app, EMAIL).await).await;
    let unknown = whole_answer(register(&app, "nobody@example.test").await).await;

    assert_eq!(known.0, StatusCode::ACCEPTED);
    assert_eq!(known, unknown);
}

#[sqlx::test]
async fn a_reset_answers_the_same_for_a_known_and_an_unknown_email(pool: PgPool) {
    // AC9, BR11, AB2
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;

    let known = ask_reset(&app, " BUDI@example.test ").await;
    let unknown = ask_reset(&app, "nobody@example.test").await;

    let known = whole_answer(known).await;
    assert_eq!(known.0, StatusCode::ACCEPTED);
    assert_eq!(known, whole_answer(unknown).await);
    let sent = mails(&pool, RESET_MAIL).await;
    assert_eq!(sent.len(), 1);
    let reset: Uuid = sqlx::query_scalar("SELECT id FROM portal_password_resets")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sent[0]["reset_id"], reset.to_string());
    let audited: Uuid = sqlx::query_scalar(
        "SELECT actor_id FROM audit_logs WHERE action = 'portal_auth.password_reset_requested'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audited, account);
    // Both take the same slot write (data.md).
    assert_eq!(
        app.count("SELECT count(*) FROM portal_mail_requests").await,
        2
    );
}

#[sqlx::test]
async fn only_the_newest_reset_link_works(pool: PgPool) {
    // AC10, BR12
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;
    ask_reset(&app, EMAIL).await;
    let first = reset_token(&app, account).await;
    pass_a_minute(&pool).await;

    ask_reset(&app, EMAIL).await;
    let second = reset_token(&app, account).await;

    assert_link_invalid(post(&app, RESET_OPEN, json!({ "token": first })).await).await;
    assert_link_invalid(confirm_reset(&app, &first).await).await;
    let life: f64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM expires_at - requested_at)::float8 FROM portal_password_resets",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!((life - 1800.0).abs() < 1.0, "{life}");
    assert_eq!(
        confirm_reset(&app, &second).await.status(),
        StatusCode::NO_CONTENT
    );
}

#[sqlx::test]
async fn opening_a_link_does_not_use_it_and_saving_does(pool: PgPool) {
    // AC11, BR13
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;
    ask_reset(&app, EMAIL).await;
    let token = reset_token(&app, account).await;

    for _ in 0..2 {
        let opened = post(&app, RESET_OPEN, json!({ "token": token })).await;
        assert_eq!(opened.status(), StatusCode::NO_CONTENT);
    }

    assert_eq!(
        confirm_reset(&app, &token).await.status(),
        StatusCode::NO_CONTENT
    );
    assert_link_invalid(confirm_reset(&app, &token).await).await;
}

#[sqlx::test]
async fn a_finished_reset_ends_every_session_removes_the_lock_and_sends_a_notice(pool: PgPool) {
    // AC12, BR14
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;
    let one = app.portal_token(account).await;
    let two = app.portal_token(account).await;
    sqlx::query("UPDATE portal_accounts SET locked_until = now() + interval '15 minutes'")
        .execute(&pool)
        .await
        .unwrap();
    ask_reset(&app, EMAIL).await;
    let token = reset_token(&app, account).await;

    assert_eq!(
        confirm_reset(&app, &token).await.status(),
        StatusCode::NO_CONTENT
    );

    for session in [one, two] {
        let me = app.get("/portal/me", Some(&session)).await;
        assert_eq!(me.status(), StatusCode::UNAUTHORIZED);
    }
    let sent = mails(&pool, CHANGED_MAIL).await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["account_id"], account.to_string());
    assert_eq!(audit_count(&pool, "portal_auth.password_reset").await, 1);
    assert_eq!(
        login_status(&app, EMAIL, ADMIN_PASSWORD).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        login_status(&app, EMAIL, NEW_PASSWORD).await,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn an_account_from_google_gets_its_first_password_by_reset(pool: PgPool) {
    // AC13, BR15
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, false).await;
    sqlx::query("INSERT INTO portal_identities (provider, subject, account_id) VALUES ('google', 'sub-1', $1)")
        .bind(account)
        .execute(&pool)
        .await
        .unwrap();
    ask_reset(&app, EMAIL).await;
    let token = reset_token(&app, account).await;

    assert_eq!(
        confirm_reset(&app, &token).await.status(),
        StatusCode::NO_CONTENT
    );

    assert_eq!(
        login_status(&app, EMAIL, NEW_PASSWORD).await,
        StatusCode::OK
    );
    assert_eq!(app.count("SELECT count(*) FROM portal_identities").await, 1);
}

#[sqlx::test]
async fn one_email_gets_at_most_three_mails_per_hour(pool: PgPool) {
    // AC19, AB3, BR21
    let app = TestApp::new(pool.clone()).await;
    app.seed_portal_account(EMAIL, true).await;

    for i in 0..100 {
        let ip = format!("198.51.100.{i}");
        let res = app
            .send(post_from(RESETS, &ip, &json!({ "email": EMAIL })))
            .await;
        assert_eq!(res.status(), StatusCode::ACCEPTED);
        pass_a_minute(&pool).await;
    }

    assert_eq!(mails(&pool, RESET_MAIL).await.len(), 3);
    // The window ends: the next request sends again.
    sqlx::query(
        "UPDATE portal_mail_requests SET window_started_at = now() - interval '61 minutes'",
    )
    .execute(&pool)
    .await
    .unwrap();
    ask_reset(&app, EMAIL).await;
    assert_eq!(mails(&pool, RESET_MAIL).await.len(), 4);
}

#[sqlx::test]
async fn a_second_request_within_a_minute_sends_nothing(pool: PgPool) {
    // AC26, BR27
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;

    ask_reset(&app, EMAIL).await;
    let first = reset_token(&app, account).await;
    let again = ask_reset(&app, EMAIL).await;

    assert_eq!(again.status(), StatusCode::ACCEPTED);
    assert_eq!(mails(&pool, RESET_MAIL).await.len(), 1);
    let opened = post(&app, RESET_OPEN, json!({ "token": first })).await;
    assert_eq!(
        opened.status(),
        StatusCode::NO_CONTENT,
        "the older link stays alive"
    );
    pass_a_minute(&pool).await;
    ask_reset(&app, EMAIL).await;
    assert_eq!(mails(&pool, RESET_MAIL).await.len(), 2);
}

#[sqlx::test]
async fn a_replayed_registration_sends_one_mail(pool: PgPool) {
    // AB14, S11 exception, T08
    let app = TestApp::new(pool.clone()).await;
    app.seed_portal_account("known@example.test", true).await;

    for email in ["new@example.test", "known@example.test"] {
        for _ in 0..2 {
            assert_eq!(register(&app, email).await.status(), StatusCode::ACCEPTED);
        }
    }
    let token = registration_token(&app, "new@example.test").await;
    for email in ["new@example.test", "known@example.test"] {
        let all = join_all((0..10).map(|_| register(&app, email))).await;
        assert!(all.iter().all(|res| res.status() == StatusCode::ACCEPTED));
    }
    // The same with no earlier row.
    let all = join_all((0..10).map(|_| register(&app, "parallel@example.test"))).await;
    assert!(all.iter().all(|res| res.status() == StatusCode::ACCEPTED));

    assert_eq!(mails(&pool, CONFIRMATION_MAIL).await.len(), 2);
    assert_eq!(mails(&pool, ACCOUNT_EXISTS_MAIL).await.len(), 1);
    let opened = post(&app, REGISTRATION_OPEN, json!({ "token": token })).await;
    assert_eq!(
        opened.status(),
        StatusCode::OK,
        "the first link still works"
    );
}

#[sqlx::test]
async fn a_replayed_reset_request_sends_one_mail(pool: PgPool) {
    // AB15, S11 exception, T08
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;

    for _ in 0..2 {
        assert_eq!(ask_reset(&app, EMAIL).await.status(), StatusCode::ACCEPTED);
    }
    let token = reset_token(&app, account).await;
    let all = join_all((0..10).map(|_| ask_reset(&app, EMAIL))).await;
    assert!(all.iter().all(|res| res.status() == StatusCode::ACCEPTED));

    assert_eq!(mails(&pool, RESET_MAIL).await.len(), 1);
    assert_eq!(
        audit_count(&pool, "portal_auth.password_reset_requested").await,
        1
    );
    let opened = post(&app, RESET_OPEN, json!({ "token": token })).await;
    assert_eq!(
        opened.status(),
        StatusCode::NO_CONTENT,
        "the first link still works"
    );
}

#[sqlx::test]
async fn a_replayed_reset_save_changes_the_password_once(pool: PgPool) {
    // AB16, AB4, S11 exception, T07, T08
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;
    ask_reset(&app, EMAIL).await;
    let token = reset_token(&app, account).await;

    let all = join_all((0..10).map(|_| confirm_reset(&app, &token))).await;

    let done = all
        .iter()
        .filter(|res| res.status() == StatusCode::NO_CONTENT)
        .count();
    assert_eq!(done, 1);
    for res in all {
        if res.status() != StatusCode::NO_CONTENT {
            assert_link_invalid(res).await;
        }
    }
    assert_link_invalid(confirm_reset(&app, &token).await).await;
    assert_eq!(mails(&pool, CHANGED_MAIL).await.len(), 1);
    assert_eq!(audit_count(&pool, "portal_auth.password_reset").await, 1);
}

#[sqlx::test]
async fn one_registration_link_makes_one_account(pool: PgPool) {
    // T07
    let app = TestApp::new(pool.clone()).await;
    register(&app, EMAIL).await;
    let token = registration_token(&app, EMAIL).await;

    let all = join_all((0..10).map(|_| confirm_registration(&app, &token))).await;

    let done = all
        .iter()
        .filter(|res| res.status() == StatusCode::NO_CONTENT)
        .count();
    assert_eq!(done, 1);
    assert_eq!(app.count("SELECT count(*) FROM portal_accounts").await, 1);
    assert_eq!(audit_count(&pool, "portal_auth.account_created").await, 1);
}

#[sqlx::test]
async fn a_registration_link_of_an_email_with_an_account_is_refused(pool: PgPool) {
    // BR1: a Google sign-up landed between the mail and the save.
    let app = TestApp::new(pool.clone()).await;
    register(&app, EMAIL).await;
    let token = registration_token(&app, EMAIL).await;
    app.seed_portal_account(EMAIL, false).await;

    assert_link_invalid(confirm_registration(&app, &token).await).await;
    assert_eq!(app.count("SELECT count(*) FROM portal_accounts").await, 1);
}

#[sqlx::test]
async fn registration_and_reset_answer_after_the_same_minimum_time(pool: PgPool) {
    // AB2: also for a blocked slot.
    let floor = Duration::from_millis(250);
    let mut config = Config::for_tests();
    config.min_mail_answer = floor;
    let app = TestApp::with_config(pool.clone(), Arc::new(MemoryStore::default()), config).await;
    app.seed_portal_account(EMAIL, true).await;

    for (uri, email) in [
        (RESETS, EMAIL),
        (RESETS, EMAIL), // blocked
        (RESETS, "nobody@example.test"),
        (REGISTRATIONS, EMAIL),
        (REGISTRATIONS, "new@example.test"),
        (REGISTRATIONS, "new@example.test"), // blocked
    ] {
        let body = if uri == RESETS {
            json!({ "email": email })
        } else {
            json!({ "name": "Budi", "email": email })
        };
        let start = std::time::Instant::now();
        assert_eq!(post(&app, uri, body).await.status(), StatusCode::ACCEPTED);
        assert!(start.elapsed() >= floor, "{uri} {email}");
    }
}

#[sqlx::test]
async fn one_address_makes_at_most_sixty_mail_requests_per_hour(pool: PgPool) {
    // BR22
    let app = TestApp::new(pool.clone()).await;
    for i in 0..60 {
        let res = ask_reset(&app, &format!("p{i}@example.test")).await;
        assert_eq!(res.status(), StatusCode::ACCEPTED);
    }

    for res in [ask_reset(&app, EMAIL).await, register(&app, EMAIL).await] {
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(res.headers().contains_key(header::RETRY_AFTER));
    }
    assert_eq!(
        app.count("SELECT count(*) FROM portal_mail_requests").await,
        60
    );
    let other = app
        .send(post_from(
            RESETS,
            "198.51.100.7",
            &json!({ "email": EMAIL }),
        ))
        .await;
    assert_eq!(other.status(), StatusCode::ACCEPTED);
}

#[sqlx::test]
async fn every_link_route_fails_closed_without_the_limit_store(pool: PgPool) {
    let app = TestApp::with_limiter(pool.clone(), Arc::new(BrokenStore)).await;

    for (uri, body) in valid_bodies() {
        let res = post(&app, uri, body).await;
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE, "{uri}");
    }
    assert_eq!(
        app.count("SELECT count(*) FROM portal_mail_requests").await,
        0
    );
}

fn valid_bodies() -> [(&'static str, Value); 6] {
    [
        (REGISTRATIONS, json!({ "name": "Budi", "email": EMAIL })),
        (REGISTRATION_OPEN, json!({ "token": "v4.local.x" })),
        (
            REGISTRATION_CONFIRM,
            json!({ "token": "v4.local.x", "name": "Budi", "password": NEW_PASSWORD }),
        ),
        (RESETS, json!({ "email": EMAIL })),
        (RESET_OPEN, json!({ "token": "v4.local.x" })),
        (
            RESET_CONFIRM,
            json!({ "token": "v4.local.x", "password": NEW_PASSWORD }),
        ),
    ]
}

#[sqlx::test]
async fn a_bad_body_is_refused(pool: PgPool) {
    let app = TestApp::new(pool.clone()).await;
    for (uri, mut body) in valid_bodies() {
        body["extra"] = json!(1);
        let res = post(&app, uri, body).await;
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{uri}");
    }
    for body in [
        json!({ "name": "  ", "email": EMAIL }),
        json!({ "name": "x".repeat(121), "email": EMAIL }),
        json!({ "name": "Budi", "email": "not-an-email" }),
    ] {
        let res = post(&app, REGISTRATIONS, body).await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
    let large = json!({ "email": "x".repeat(9 * 1024) });
    assert_eq!(
        post(&app, RESETS, large).await.status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );
}

#[sqlx::test]
async fn a_common_password_is_refused_and_the_link_stays(pool: PgPool) {
    // BR6
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;
    ask_reset(&app, EMAIL).await;
    register(&app, "new@example.test").await;
    let reset = reset_token(&app, account).await;
    let registration = registration_token(&app, "new@example.test").await;

    for (uri, body) in [
        (
            RESET_CONFIRM,
            json!({ "token": reset, "password": "password1234" }),
        ),
        (
            REGISTRATION_CONFIRM,
            json!({ "token": registration, "name": "Budi", "password": "password1234" }),
        ),
    ] {
        let res = post(&app, uri, body).await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        let detail = body_json(res).await["details"][0].clone();
        assert_eq!(detail["code"], "password_too_common", "{uri}");
        // The field of the request body, so the form can mark it.
        assert_eq!(detail["path"], "password", "{uri}");
    }

    assert_eq!(
        confirm_reset(&app, &reset).await.status(),
        StatusCode::NO_CONTENT
    );
}

async fn change_password(app: &TestApp, token: &str) -> Response {
    let body = json!({ "current_password": ADMIN_PASSWORD, "new_password": NEW_PASSWORD });
    let mut request = post_from("/portal/me/password", "203.0.113.9", &body);
    let bearer = format!("Bearer {token}").parse().unwrap();
    request.headers_mut().insert(header::AUTHORIZATION, bearer);
    app.send(request).await
}

/// Runs `request` while another transaction holds the account row. That transaction stores a
/// session after the request began, as a parallel sign-in does, and then commits.
async fn with_a_sign_in_meanwhile(
    pool: &PgPool,
    account: Uuid,
    request: impl Future<Output = Response>,
) -> Response {
    let mut sign_in = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM portal_accounts WHERE id = $1 FOR UPDATE")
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
            "INSERT INTO portal_sessions (id, account_id, created_at, last_seen_at, expires_at)
             VALUES ($1, $2, clock_timestamp(), clock_timestamp(), now() + interval '7 days')",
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

#[sqlx::test]
async fn a_reset_also_ends_a_session_made_while_it_waited(pool: PgPool) {
    // BR14
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;
    ask_reset(&app, EMAIL).await;
    let token = reset_token(&app, account).await;

    let res = with_a_sign_in_meanwhile(&pool, account, confirm_reset(&app, &token)).await;

    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let live = "SELECT count(*) FROM portal_sessions WHERE revoked_at IS NULL";
    assert_eq!(app.count(live).await, 0);
}

#[sqlx::test]
async fn a_password_change_also_ends_a_session_made_while_it_waited(pool: PgPool) {
    // BR23
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;
    let session = app.portal_token(account).await;

    let res = with_a_sign_in_meanwhile(&pool, account, change_password(&app, &session)).await;

    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let live = "SELECT count(*) FROM portal_sessions WHERE revoked_at IS NULL";
    assert_eq!(app.count(live).await, 1, "only the caller stays");
}

#[sqlx::test]
async fn a_password_change_ends_an_open_reset_link(pool: PgPool) {
    // S25: the link was sent for the old password.
    let app = TestApp::new(pool.clone()).await;
    let account = app.seed_portal_account(EMAIL, true).await;
    let session = app.portal_token(account).await;
    ask_reset(&app, EMAIL).await;
    let token = reset_token(&app, account).await;

    assert_eq!(
        change_password(&app, &session).await.status(),
        StatusCode::NO_CONTENT
    );

    assert_link_invalid(post(&app, RESET_OPEN, json!({ "token": token })).await).await;
    assert_link_invalid(confirm_reset(&app, &token).await).await;
}
