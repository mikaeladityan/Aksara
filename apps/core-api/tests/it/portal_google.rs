//! Sign-in with Google through the real router, with a fake token endpoint (AC14 to AC18, AC24,
//! AB5, AB6, AB8).

// clippy's allow-unwrap-in-tests covers #[test] fns, not these helpers.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a setup failure must abort the test"
)]

use std::{collections::HashMap, sync::Arc};

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use core_api::config::Config;
use futures::future::join_all;
use platform::{
    oidc::{ExchangeError, fakes::FakeExchanger},
    rate_limit::RateLimitStore,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use time::OffsetDateTime;
use url::Url;
use uuid::Uuid;

use crate::common::{ADMIN_PASSWORD, BrokenStore, PORTAL_BFF_SECRET, TestApp, body_json};

const EMAIL: &str = "budi@example.test";
const START: &str = "/portal/auth/google/start";
const FINISH: &str = "/portal/auth/google/finish";
const LINK: &str = "/portal/auth/google/link";

struct Google {
    app: TestApp,
    fake: Arc<FakeExchanger>,
}

/// One round trip that Google started: what the BFF keeps, and what the address carries.
struct Flow {
    token: String,
    query: HashMap<String, String>,
}

impl Flow {
    fn get(&self, key: &str) -> &str {
        self.query.get(key).unwrap()
    }
}

async fn setup(pool: PgPool) -> Google {
    let fake = Arc::new(FakeExchanger::default());
    let app = TestApp::with_google(pool, Config::for_tests(), fake.clone()).await;
    Google { app, fake }
}

async fn post(app: &TestApp, uri: &str, body: Value) -> Response {
    let request = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::USER_AGENT, "Mozilla/5.0 test")
        .header("x-client-ip", "203.0.113.9")
        .header("x-bff-secret", PORTAL_BFF_SECRET)
        .body(Body::from(body.to_string()))
        .unwrap();
    app.send(request).await
}

/// The claims that Google sends for this flow, of a Workspace address: Google owns it (BR17).
fn claims(flow: &Flow, sub: &str, email: &str) -> Value {
    json!({
        "iss": "https://accounts.google.com",
        "aud": "test-only-client-id",
        "exp": OffsetDateTime::now_utc().unix_timestamp() + 600,
        "nonce": flow.get("nonce"),
        "sub": sub,
        "email": email,
        "email_verified": true,
        "hd": "example.test",
        "name": "Budi Santoso",
    })
}

fn id_token(claims: &Value) -> String {
    format!(
        "e30.{}.signature",
        URL_SAFE_NO_PAD.encode(claims.to_string())
    )
}

impl Google {
    async fn start(&self) -> Flow {
        let res = post(&self.app, START, json!({})).await;
        assert_eq!(res.status(), StatusCode::OK);
        let body = body_json(res).await;
        let url = Url::parse(body["authorization_url"].as_str().unwrap()).unwrap();
        Flow {
            token: body["flow_token"].as_str().unwrap().to_owned(),
            query: url.query_pairs().into_owned().collect(),
        }
    }

    /// Google answers `code` with these claims.
    fn answers(&self, code: &str, claims: &Value) {
        self.fake.set(code, Ok(id_token(claims)));
    }

    async fn finish(&self, flow: &Flow, code: &str, state: &str) -> Response {
        let body = json!({ "code": code, "state": state, "flow_token": flow.token });
        post(&self.app, FINISH, body).await
    }

    /// A whole round trip of one identity.
    async fn sign_in(&self, sub: &str, email: &str) -> Response {
        let flow = self.start().await;
        let code = Uuid::now_v7().to_string();
        self.answers(&code, &claims(&flow, sub, email));
        self.finish(&flow, &code, flow.get("state")).await
    }

    /// A round trip whose claims the test changes.
    async fn sign_in_with(&self, change: impl FnOnce(&mut Value)) -> Response {
        let flow = self.start().await;
        let mut claims = claims(&flow, "sub-1", EMAIL);
        change(&mut claims);
        self.answers("code", &claims);
        self.finish(&flow, "code", flow.get("state")).await
    }

    async fn link(&self, challenge: &str, password: &str) -> Response {
        let body = json!({ "challenge_token": challenge, "password": password });
        post(&self.app, LINK, body).await
    }

    /// The link challenge of an account with a password.
    async fn challenge(&self, sub: &str) -> String {
        let body = body_json(self.sign_in(sub, EMAIL).await).await;
        assert_eq!(body["status"], "link_required", "{body}");
        body["challenge_token"].as_str().unwrap().to_owned()
    }

    async fn me(&self, token: &str) -> Value {
        body_json(self.app.get("/portal/me", Some(token)).await).await
    }

    async fn link_identity(&self, account: Uuid, sub: &str) {
        sqlx::query("INSERT INTO portal_identities (provider, subject, account_id) VALUES ('google', $1, $2)")
            .bind(sub)
            .bind(account)
            .execute(self.app.pool())
            .await
            .unwrap();
    }
}

/// The session token of a finished sign-in.
async fn session(res: Response) -> String {
    assert_eq!(res.status(), StatusCode::OK);
    let body = body_json(res).await;
    assert_eq!(body["status"], "authenticated", "{body}");
    assert!(body["expires_at"].is_string());
    body["token"].as_str().unwrap().to_owned()
}

/// The session token of a finished link: the same body as a password sign-in.
async fn linked(res: Response) -> String {
    assert_eq!(res.status(), StatusCode::OK);
    body_json(res).await["token"].as_str().unwrap().to_owned()
}

async fn assert_code(res: Response, status: StatusCode, code: &str) {
    assert_eq!(res.status(), status);
    assert_eq!(body_json(res).await["code"], code);
}

async fn assert_nothing_stored(google: &Google) {
    for sql in [
        "SELECT count(*) FROM portal_accounts",
        "SELECT count(*) FROM portal_identities",
        "SELECT count(*) FROM portal_sessions",
    ] {
        assert_eq!(google.app.count(sql).await, 0, "{sql}");
    }
}

async fn audit_methods(pool: &PgPool, action: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT payload->>'method' FROM audit_logs WHERE action = $1 ORDER BY id")
        .bind(action)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn the_start_returns_the_google_address_of_a_code_flow_with_pkce(pool: PgPool) {
    let google = setup(pool).await;

    let flow = google.start().await;

    for (key, value) in [
        ("client_id", "test-only-client-id"),
        (
            "redirect_uri",
            "http://localhost:5185/login/google/callback",
        ),
        ("response_type", "code"),
        ("scope", "openid email profile"),
        ("code_challenge_method", "S256"),
    ] {
        assert_eq!(flow.get(key), value, "{key}");
    }
    let other = google.start().await;
    for key in ["state", "nonce", "code_challenge"] {
        assert!(flow.get(key).len() >= 43, "{key}");
        assert_ne!(flow.get(key), other.get(key), "{key}");
    }
    google.answers("code", &claims(&flow, "sub-1", EMAIL));
    google.finish(&flow, "code", flow.get("state")).await;
    let (code, verifier) = google.fake.calls().pop().unwrap();
    assert_eq!(code, "code");
    assert_eq!(
        URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())),
        flow.get("code_challenge")
    );
}

#[sqlx::test]
async fn a_new_email_gets_an_account_and_a_session_without_a_mail(pool: PgPool) {
    // AC14, BR17
    let google = setup(pool.clone()).await;
    sqlx::query(
        "INSERT INTO portal_registrations (id, email, name, expires_at)
         VALUES ($1, $2, 'Budi', now() + interval '1 day')",
    )
    .bind(Uuid::now_v7())
    .bind(EMAIL)
    .execute(&pool)
    .await
    .unwrap();

    let token = session(google.sign_in("sub-1", " Budi@Example.TEST ").await).await;

    let me = google.me(&token).await;
    assert_eq!(me["email"], EMAIL);
    assert_eq!(me["name"], "Budi Santoso");
    assert_eq!(me["has_password"], false);
    assert_eq!(me["google_linked"], true);
    let app = &google.app;
    assert_eq!(
        app.count("SELECT count(*) FROM portal_registrations").await,
        0
    );
    assert_eq!(app.count("SELECT count(*) FROM outbox_jobs").await, 0);
    assert_eq!(
        audit_methods(&pool, "portal_auth.account_created").await,
        ["google"]
    );
    assert_eq!(audit_methods(&pool, "portal_auth.login").await, ["google"]);
}

/// The claims of an address that Google does not own: verified, no `gmail.com`, no `hd`.
fn without_hd(claims: &mut Value) {
    claims.as_object_mut().unwrap().remove("hd");
}

#[sqlx::test]
async fn a_new_address_that_google_does_not_own_creates_nothing(pool: PgPool) {
    // AC27, BR28: the person confirms the email by mail link first.
    let google = setup(pool.clone()).await;
    sqlx::query(
        "INSERT INTO portal_registrations (id, email, name, expires_at)
         VALUES ($1, $2, 'Budi', now() + interval '1 day')",
    )
    .bind(Uuid::now_v7())
    .bind(EMAIL)
    .execute(&pool)
    .await
    .unwrap();

    for hd in [None, Some("")] {
        let res = google
            .sign_in_with(|c| {
                without_hd(c);
                if let Some(hd) = hd {
                    c["hd"] = json!(hd);
                }
            })
            .await;
        assert_code(res, StatusCode::CONFLICT, "google_confirm_email").await;
    }

    assert_nothing_stored(&google).await;
    let app = &google.app;
    assert_eq!(
        app.count("SELECT count(*) FROM portal_registrations").await,
        1
    );
    for sql in [
        "SELECT count(*) FROM audit_logs",
        "SELECT count(*) FROM outbox_jobs",
    ] {
        assert_eq!(app.count(sql).await, 0, "{sql}");
    }
}

#[sqlx::test]
async fn an_old_google_identity_of_a_lost_company_address_opens_nothing(pool: PgPool) {
    // AB18, S23: the address may have a new owner, and Google does not know it.
    let google = setup(pool.clone()).await;

    let flow = google.start().await;
    let mut old = claims(&flow, "sub-old-owner", "name@company.test");
    without_hd(&mut old);
    google.answers("old", &old);
    let res = google.finish(&flow, "old", flow.get("state")).await;

    assert_code(res, StatusCode::CONFLICT, "google_confirm_email").await;
    assert_nothing_stored(&google).await;
}

#[sqlx::test]
async fn a_gmail_or_a_workspace_address_gets_an_account_at_once(pool: PgPool) {
    // BR17
    let google = setup(pool.clone()).await;

    let flow = google.start().await;
    let mut gmail = claims(&flow, "sub-gmail", "Budi@Gmail.com");
    without_hd(&mut gmail);
    google.answers("gmail", &gmail);
    let gmail = google.finish(&flow, "gmail", flow.get("state")).await;
    session(gmail).await;
    session(google.sign_in("sub-workspace", "siti@company.test").await).await;

    assert_eq!(
        google
            .app
            .count("SELECT count(*) FROM portal_accounts")
            .await,
        2
    );
    // Only the exact domain: a look-alike is not Gmail.
    let res = google
        .sign_in_with(|c| {
            without_hd(c);
            c["sub"] = json!("sub-lookalike");
            c["email"] = json!("budi@notgmail.com");
        })
        .await;
    assert_code(res, StatusCode::CONFLICT, "google_confirm_email").await;
}

#[sqlx::test]
async fn an_address_that_google_does_not_own_still_links_and_signs_in(pool: PgPool) {
    // BR28: only the new account needs the proof. A known `sub` and an account are unchanged.
    let google = setup(pool.clone()).await;
    google.app.seed_portal_account(EMAIL, true).await;

    let body = body_json(google.sign_in_with(without_hd).await).await;
    assert_eq!(body["status"], "link_required", "{body}");
    let challenge = body["challenge_token"].as_str().unwrap();
    linked(google.link(challenge, ADMIN_PASSWORD).await).await;

    session(google.sign_in_with(without_hd).await).await;
}

#[sqlx::test]
async fn the_name_is_cut_and_falls_back_to_the_email(pool: PgPool) {
    let google = setup(pool.clone()).await;
    let long = format!("{} {}", "a".repeat(119), "b".repeat(100));

    let one = google.sign_in_with(|c| c["name"] = json!(long)).await;
    assert_eq!(
        google.me(&session(one).await).await["name"],
        "a".repeat(119)
    );
    let flow = google.start().await;
    let mut nameless = claims(&flow, "sub-2", "siti@example.test");
    nameless.as_object_mut().unwrap().remove("name");
    google.answers("two", &nameless);
    let two = google.finish(&flow, "two", flow.get("state")).await;
    assert_eq!(google.me(&session(two).await).await["name"], "siti");
}

#[sqlx::test]
async fn a_known_sub_opens_its_account_whatever_email_google_names(pool: PgPool) {
    // AC15, BR16
    let google = setup(pool.clone()).await;
    let first = session(google.sign_in("sub-1", EMAIL).await).await;
    let id = google.me(&first).await["id"].clone();

    let again = session(google.sign_in("sub-1", "changed@example.test").await).await;

    let me = google.me(&again).await;
    assert_eq!(me["id"], id);
    assert_eq!(me["email"], EMAIL);
    assert_eq!(
        google
            .app
            .count("SELECT count(*) FROM portal_accounts")
            .await,
        1
    );
}

#[sqlx::test]
async fn an_email_that_google_did_not_verify_is_refused(pool: PgPool) {
    // AC16, BR18
    let google = setup(pool.clone()).await;

    for value in [json!(false), json!("false"), json!(1), Value::Null] {
        let res = google
            .sign_in_with(|c| c["email_verified"] = value.clone())
            .await;
        assert_code(
            res,
            StatusCode::UNPROCESSABLE_ENTITY,
            "google_email_unverified",
        )
        .await;
    }
    assert_nothing_stored(&google).await;

    let text = google
        .sign_in_with(|c| c["email_verified"] = json!("true"))
        .await;
    session(text).await;
}

#[sqlx::test]
async fn an_account_with_a_password_is_linked_only_after_that_password(pool: PgPool) {
    // AC17, AB6, BR19
    let google = setup(pool.clone()).await;
    let account = google.app.seed_portal_account(EMAIL, true).await;

    let body = body_json(google.sign_in("sub-1", "BUDI@example.test").await).await;

    assert_eq!(body["status"], "link_required");
    assert_eq!(body["email"], EMAIL);
    assert!(body.get("token").is_none());
    let challenge = body["challenge_token"].as_str().unwrap();
    for sql in [
        "SELECT count(*) FROM portal_identities",
        "SELECT count(*) FROM portal_sessions",
    ] {
        assert_eq!(google.app.count(sql).await, 0, "{sql}");
    }

    let wrong = google.link(challenge, "not the password").await;
    assert_code(wrong, StatusCode::UNAUTHORIZED, "invalid_credentials").await;
    let token = linked(google.link(challenge, ADMIN_PASSWORD).await).await;

    let me = google.me(&token).await;
    assert_eq!(me["id"], account.to_string());
    assert_eq!(me["google_linked"], true);
    assert_eq!(
        audit_methods(&pool, "portal_auth.login").await,
        ["google_link"]
    );
    let linked_rows = "SELECT count(*) FROM audit_logs WHERE action = 'portal_auth.google_linked'";
    assert_eq!(google.app.count(linked_rows).await, 1);
    // The next sign-in asks nothing.
    session(google.sign_in("sub-1", EMAIL).await).await;
}

#[sqlx::test]
async fn another_google_identity_of_the_same_email_is_refused(pool: PgPool) {
    // AC18, AC24, BR20, BR25
    for with_password in [false, true] {
        sqlx::query("DELETE FROM portal_identities")
            .execute(&pool)
            .await
            .unwrap();
        let google = setup(pool.clone()).await;
        let email = format!("budi-{with_password}@example.test");
        let account = google.app.seed_portal_account(&email, with_password).await;
        google.link_identity(account, "sub-first").await;

        let res = google.sign_in("sub-second", &email).await;

        assert_code(res, StatusCode::CONFLICT, "google_other_identity").await;
        assert_eq!(
            google
                .app
                .count("SELECT count(*) FROM portal_sessions")
                .await,
            0
        );
        assert_eq!(
            google
                .app
                .count("SELECT count(*) FROM portal_identities")
                .await,
            1
        );
    }
}

#[sqlx::test]
async fn a_forged_return_opens_nothing(pool: PgPool) {
    // AB5
    let google = setup(pool.clone()).await;
    let flow = google.start().await;
    let other = google.start().await;
    google.answers("code", &claims(&flow, "sub-1", EMAIL));

    // Another state, and the flow of another browser.
    for res in [
        google.finish(&flow, "code", "forged").await,
        google.finish(&flow, "code", other.get("state")).await,
        google.finish(&other, "code", flow.get("state")).await,
    ] {
        assert_code(res, StatusCode::UNAUTHORIZED, "google_flow_invalid").await;
    }
    assert!(google.fake.calls().is_empty(), "no call to Google");
    // A code of another browser, or a code that Google saw before: Google refuses it.
    let res = google.finish(&flow, "used-code", flow.get("state")).await;
    assert_code(res, StatusCode::UNAUTHORIZED, "google_flow_invalid").await;
    // The nonce of another flow.
    let res = google.finish(&other, "code", other.get("state")).await;
    assert_code(res, StatusCode::UNAUTHORIZED, "google_flow_invalid").await;
    // A token of another kind, and a broken one.
    for token in [
        "v4.local.forged".to_owned(),
        google
            .app
            .portal_token(
                google
                    .app
                    .seed_portal_account("x@example.test", false)
                    .await,
            )
            .await,
    ] {
        let body = json!({ "code": "code", "state": flow.get("state"), "flow_token": token });
        let res = post(&google.app, FINISH, body).await;
        assert_code(res, StatusCode::UNAUTHORIZED, "google_flow_invalid").await;
    }
    assert_eq!(
        google
            .app
            .count("SELECT count(*) FROM portal_accounts")
            .await,
        1
    );
    assert_eq!(
        google
            .app
            .count("SELECT count(*) FROM portal_identities")
            .await,
        0
    );
    assert_eq!(audit_methods(&pool, "portal_auth.login").await.len(), 0);
}

#[sqlx::test]
async fn claims_that_do_not_fit_are_refused(pool: PgPool) {
    // S20, S23
    let google = setup(pool.clone()).await;
    let past = OffsetDateTime::now_utc().unix_timestamp() - 1;
    let changes = [
        ("iss", json!("https://evil.example.test")),
        ("aud", json!("another-client")),
        ("aud", json!(["test-only-client-id", "another-client"])),
        ("exp", json!(past)),
        ("exp", json!("never")),
        ("nonce", json!("another-nonce")),
        ("sub", json!("")),
        ("sub", json!("x".repeat(256))),
        ("email", json!("")),
        ("email", json!("x".repeat(255))),
        // The same check as the email of the request DTOs (S23).
        ("email", json!("budi santoso@example.test")),
        ("email", json!("@example.test")),
        ("email", json!("budi@")),
        ("email", json!("budi@@example.test")),
    ];
    for (key, value) in changes {
        let res = google.sign_in_with(|c| c[key] = value.clone()).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{key} {value}");
    }
    let flow = google.start().await;
    google.fake.set("junk", Ok("not-a-token".to_owned()));
    let res = google.finish(&flow, "junk", flow.get("state")).await;
    assert_code(res, StatusCode::UNAUTHORIZED, "google_flow_invalid").await;
    assert_nothing_stored(&google).await;

    let short = google
        .sign_in_with(|c| c["iss"] = json!("accounts.google.com"))
        .await;
    session(short).await;
}

#[sqlx::test]
async fn parallel_first_sign_ins_of_one_sub_give_one_account(pool: PgPool) {
    // AB8, D12, D13
    let google = setup(pool.clone()).await;

    let all = join_all((0..10).map(|_| google.sign_in("sub-1", EMAIL))).await;

    for res in all {
        session(res).await;
    }
    for sql in [
        "SELECT count(*) FROM portal_accounts",
        "SELECT count(*) FROM portal_identities",
        "SELECT count(*) FROM audit_logs WHERE action = 'portal_auth.account_created'",
    ] {
        assert_eq!(google.app.count(sql).await, 1, "{sql}");
    }
}

#[sqlx::test]
async fn parallel_links_give_one_identity(pool: PgPool) {
    // D12
    let google = setup(pool.clone()).await;
    google.app.seed_portal_account(EMAIL, true).await;
    let challenge = google.challenge("sub-1").await;

    let all = join_all((0..10).map(|_| google.link(&challenge, ADMIN_PASSWORD))).await;

    for res in all {
        linked(res).await;
    }
    assert_eq!(
        google
            .app
            .count("SELECT count(*) FROM portal_identities")
            .await,
        1
    );
    let linked_rows = "SELECT count(*) FROM audit_logs WHERE action = 'portal_auth.google_linked'";
    assert_eq!(google.app.count(linked_rows).await, 1);
}

#[sqlx::test]
async fn wrong_passwords_on_the_link_lock_the_account(pool: PgPool) {
    // BR8, BR19
    let google = setup(pool.clone()).await;
    google.app.seed_portal_account(EMAIL, true).await;
    let challenge = google.challenge("sub-1").await;

    for _ in 0..5 {
        let res = google.link(&challenge, "not the password").await;
        assert_code(res, StatusCode::UNAUTHORIZED, "invalid_credentials").await;
    }
    let locked = google.link(&challenge, ADMIN_PASSWORD).await;

    assert_code(locked, StatusCode::UNAUTHORIZED, "invalid_credentials").await;
    assert_eq!(
        google
            .app
            .count("SELECT count(*) FROM portal_identities")
            .await,
        0
    );
    let count = "SELECT count(*) FROM audit_logs WHERE action = 'portal_auth.locked'";
    assert_eq!(google.app.count(count).await, 1);
}

#[sqlx::test]
async fn a_challenge_dies_with_a_password_change_and_cannot_be_forged(pool: PgPool) {
    // BR19
    let google = setup(pool.clone()).await;
    let account = google.app.seed_portal_account(EMAIL, true).await;
    let challenge = google.challenge("sub-1").await;
    let session_token = google.app.portal_token(account).await;

    for token in ["v4.local.forged", &session_token] {
        let res = google.link(token, ADMIN_PASSWORD).await;
        assert_code(res, StatusCode::UNAUTHORIZED, "challenge_expired").await;
    }
    sqlx::query("UPDATE portal_accounts SET password_changed_at = now() + interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();
    let res = google.link(&challenge, ADMIN_PASSWORD).await;

    assert_code(res, StatusCode::UNAUTHORIZED, "challenge_expired").await;
    assert_eq!(
        google
            .app
            .count("SELECT count(*) FROM portal_identities")
            .await,
        0
    );
}

#[sqlx::test]
async fn a_challenge_does_not_replace_a_linked_identity(pool: PgPool) {
    // BR25
    let google = setup(pool.clone()).await;
    let account = google.app.seed_portal_account(EMAIL, true).await;
    let challenge = google.challenge("sub-second").await;
    google.link_identity(account, "sub-first").await;

    let res = google.link(&challenge, ADMIN_PASSWORD).await;

    assert_code(res, StatusCode::CONFLICT, "google_other_identity").await;
    assert_eq!(
        google
            .app
            .count("SELECT count(*) FROM portal_sessions")
            .await,
        0
    );
}

#[sqlx::test]
async fn without_a_google_client_or_an_answer_the_sign_in_is_unavailable(pool: PgPool) {
    let fake = Arc::new(FakeExchanger::default());
    let mut config = Config::for_tests();
    config.google = None;
    let off = Google {
        app: TestApp::with_google(pool.clone(), config, fake.clone()).await,
        fake,
    };
    let res = post(&off.app, START, json!({})).await;
    assert_code(res, StatusCode::SERVICE_UNAVAILABLE, "google_unavailable").await;
    let body = json!({ "code": "c", "state": "s", "flow_token": "t" });
    let res = post(&off.app, FINISH, body).await;
    assert_code(res, StatusCode::SERVICE_UNAVAILABLE, "google_unavailable").await;

    let google = setup(pool.clone()).await;
    let flow = google.start().await;
    google.fake.set("code", Err(ExchangeError::Unavailable));
    let res = google.finish(&flow, "code", flow.get("state")).await;
    assert_code(res, StatusCode::SERVICE_UNAVAILABLE, "google_unavailable").await;
}

fn valid_bodies() -> [(&'static str, Value); 3] {
    [
        (START, json!({})),
        (
            FINISH,
            json!({ "code": "c", "state": "s", "flow_token": "t" }),
        ),
        (
            LINK,
            json!({ "challenge_token": "t", "password": ADMIN_PASSWORD }),
        ),
    ]
}

#[sqlx::test]
async fn every_google_route_checks_the_body_and_the_address_limit(pool: PgPool) {
    let google = setup(pool.clone()).await;
    // The start takes no body.
    for (uri, mut body) in valid_bodies().into_iter().skip(1) {
        body["extra"] = json!(1);
        let res = post(&google.app, uri, body).await;
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{uri}");
    }
    for _ in 0..100 {
        let res = post(&google.app, START, json!({})).await;
        assert_eq!(res.status(), StatusCode::OK);
    }
    for (uri, body) in valid_bodies() {
        let res = post(&google.app, uri, body).await;
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS, "{uri}");
        assert!(res.headers().contains_key(header::RETRY_AFTER));
    }

    let broken: Arc<dyn RateLimitStore> = Arc::new(BrokenStore);
    let down = TestApp::with_limiter(pool, broken).await;
    for (uri, body) in valid_bodies() {
        let res = post(&down, uri, body).await;
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE, "{uri}");
    }
}
