//! AB9: after each HTTP flow, no log line, audit row, or outbox row holds an email, a name, a
//! password, a token, or a Google code (S03, J04).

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
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use core_api::config::Config;
use platform::{oidc::fakes::FakeExchanger, test_support::capture_logs};
use serde_json::{Value, json};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use url::Url;
use uuid::Uuid;

use crate::common::{ADMIN_PASSWORD, LogSink, PORTAL_BFF_SECRET, TestApp, body_json};

const EMAIL: &str = "zulaikha.pencari@example.test";
const GOOGLE_EMAIL: &str = "wirawan.pelacak@example.test";
const NAME: &str = "Zulaikha Penandatangan";
const GOOGLE_NAME: &str = "Wirawan Pelacakjejak";
const PASSWORD: &str = "the first long passphrase of all";
const CHANGED_PASSWORD: &str = "the second long passphrase of all";
const RESET_PASSWORD: &str = "the third long passphrase of all";
const CODE: &str = "google-code-that-must-not-be-stored";
const WRONG_PASSWORD: &str = "not the password at all";

/// The app and every value that no stored row may hold.
struct Run {
    app: TestApp,
    google: Arc<FakeExchanger>,
    secrets: Vec<String>,
}

impl Run {
    async fn post(&self, uri: &str, token: Option<&str>, body: Value) -> Response {
        let mut request = Request::builder()
            .method(Method::POST)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-client-ip", "203.0.113.9")
            .header("x-bff-secret", PORTAL_BFF_SECRET);
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        self.app
            .send(request.body(Body::from(body.to_string())).unwrap())
            .await
    }

    async fn ok(
        &self,
        uri: &str,
        token: Option<&str>,
        body: Value,
        status: StatusCode,
    ) -> Response {
        let res = self.post(uri, token, body).await;
        assert_eq!(res.status(), status, "{uri}");
        res
    }

    fn keep(&mut self, value: &Value) -> String {
        let text = value.as_str().unwrap().to_owned();
        self.secrets.push(text.clone());
        text
    }

    async fn login(&mut self, password: &str) -> String {
        let body = json!({ "email": EMAIL, "password": password });
        let res = self
            .ok("/portal/auth/login", None, body, StatusCode::OK)
            .await;
        let body = body_json(res).await;
        self.keep(&body["token"])
    }

    /// The token that the mail of the row would hold.
    async fn link_token(&mut self, sql: &'static str, reset: bool) -> String {
        let id: Uuid = sqlx::query_scalar(sql)
            .fetch_one(self.app.pool())
            .await
            .unwrap();
        let now = OffsetDateTime::now_utc();
        let (tokens, end) = (self.app.tokens(), now + Duration::minutes(30));
        let token = if reset {
            tokens.issue_reset_link(id, now, end).unwrap()
        } else {
            tokens.issue_registration_link(id, now, end).unwrap()
        };
        self.secrets.push(token.clone());
        token
    }

    async fn register_and_confirm(&mut self) {
        let body = json!({ "name": NAME, "email": EMAIL });
        let uri = "/portal/auth/registrations";
        self.ok(uri, None, body.clone(), StatusCode::ACCEPTED).await;
        let token = self
            .link_token("SELECT id FROM portal_registrations", false)
            .await;
        let open = json!({ "token": token });
        let uri = "/portal/auth/registrations/open";
        self.ok(uri, None, open, StatusCode::OK).await;
        let confirm = json!({ "token": token, "name": NAME, "password": PASSWORD });
        let uri = "/portal/auth/registrations/confirm";
        self.ok(uri, None, confirm, StatusCode::NO_CONTENT).await;
        // A second registration of the same email: the "account exists" mail.
        sqlx::query("DELETE FROM portal_mail_requests")
            .execute(self.app.pool())
            .await
            .unwrap();
        let uri = "/portal/auth/registrations";
        self.ok(uri, None, body, StatusCode::ACCEPTED).await;
    }

    /// Sign-in, a wrong password, a password change, one ended session, and sign-out.
    async fn sign_in_flows(&mut self) {
        let wrong = json!({ "email": EMAIL, "password": WRONG_PASSWORD });
        let uri = "/portal/auth/login";
        self.ok(uri, None, wrong, StatusCode::UNAUTHORIZED).await;
        let token = self.login(PASSWORD).await;
        let other = self.login(PASSWORD).await;
        let change = json!({ "current_password": PASSWORD, "new_password": CHANGED_PASSWORD });
        let uri = "/portal/me/password";
        self.ok(uri, Some(&token), change, StatusCode::NO_CONTENT)
            .await;
        let another = self.login(CHANGED_PASSWORD).await;
        let id: Uuid = sqlx::query_scalar(
            "SELECT id FROM portal_sessions WHERE revoked_at IS NULL ORDER BY id DESC LIMIT 1",
        )
        .fetch_one(self.app.pool())
        .await
        .unwrap();
        let res = self
            .app
            .delete(&format!("/portal/me/sessions/{id}"), Some(&token))
            .await;
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let uri = "/portal/auth/logout";
        self.ok(uri, Some(&token), json!({}), StatusCode::NO_CONTENT)
            .await;
        assert_ne!(other, another);
    }

    async fn reset_flow(&mut self) {
        let uri = "/portal/auth/password-resets";
        self.ok(uri, None, json!({ "email": EMAIL }), StatusCode::ACCEPTED)
            .await;
        let token = self
            .link_token("SELECT id FROM portal_password_resets", true)
            .await;
        let open = json!({ "token": token });
        let uri = "/portal/auth/password-resets/open";
        self.ok(uri, None, open, StatusCode::NO_CONTENT).await;
        let confirm = json!({ "token": token, "password": RESET_PASSWORD });
        let uri = "/portal/auth/password-resets/confirm";
        self.ok(uri, None, confirm, StatusCode::NO_CONTENT).await;
    }

    /// One round trip of Google, with the code, the flow, and the ID token.
    async fn google_sign_in(&mut self, sub: &str, email: &str, code: &str) -> Value {
        let uri = "/portal/auth/google/start";
        let start = body_json(self.ok(uri, None, json!({}), StatusCode::OK).await).await;
        let flow = self.keep(&start["flow_token"]);
        let url = Url::parse(start["authorization_url"].as_str().unwrap()).unwrap();
        let query = |name: &str| {
            let (_, value) = url.query_pairs().find(|(key, _)| key == name).unwrap();
            value.into_owned()
        };
        let claims = json!({
            "iss": "https://accounts.google.com",
            "aud": "test-only-client-id",
            "exp": OffsetDateTime::now_utc().unix_timestamp() + 600,
            "nonce": query("nonce"),
            "sub": sub,
            "email": email,
            "email_verified": true,
            "hd": "example.test",
            "name": GOOGLE_NAME,
        });
        let id_token = format!(
            "e30.{}.signature",
            URL_SAFE_NO_PAD.encode(claims.to_string())
        );
        self.secrets.extend([
            code.to_owned(),
            id_token.clone(),
            query("nonce"),
            query("state"),
        ]);
        self.google.set(code, Ok(id_token));
        let body = json!({ "code": code, "state": query("state"), "flow_token": flow });
        let uri = "/portal/auth/google/finish";
        body_json(self.ok(uri, None, body, StatusCode::OK).await).await
    }

    /// A new account from Google, and the link to the account with a password.
    async fn google_flows(&mut self) {
        let new = self.google_sign_in("sub-new", GOOGLE_EMAIL, CODE).await;
        self.keep(&new["token"]);
        let link = self
            .google_sign_in("sub-link", EMAIL, &format!("{CODE}-link"))
            .await;
        let challenge = self.keep(&link["challenge_token"]);
        let body = json!({ "challenge_token": challenge, "password": RESET_PASSWORD });
        let uri = "/portal/auth/google/link";
        let linked = body_json(self.ok(uri, None, body, StatusCode::OK).await).await;
        self.keep(&linked["token"]);
    }
}

/// Every column of every row, as one text each.
async fn rows(pool: &PgPool, sql: &'static str) -> Vec<String> {
    sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
}

#[sqlx::test]
async fn no_log_line_audit_row_or_outbox_row_holds_a_secret_or_personal_data(pool: PgPool) {
    // AB9, S03, J04
    let google = Arc::new(FakeExchanger::default());
    let app = TestApp::with_google(pool.clone(), Config::for_tests(), google.clone()).await;
    let secrets = [
        EMAIL,
        GOOGLE_EMAIL,
        NAME,
        GOOGLE_NAME,
        PASSWORD,
        CHANGED_PASSWORD,
        RESET_PASSWORD,
        ADMIN_PASSWORD,
        WRONG_PASSWORD,
    ];
    let mut run = Run {
        app,
        google,
        secrets: secrets.map(str::to_owned).to_vec(),
    };

    let sink = LogSink::default();
    let writer = sink.clone();
    let guard = capture_logs(
        tracing_subscriber::fmt()
            .json()
            .with_env_filter("trace")
            .with_writer(move || writer.clone())
            .finish(),
    );

    run.register_and_confirm().await;
    run.sign_in_flows().await;
    run.reset_flow().await;
    run.google_flows().await;
    drop(guard);

    let audit = rows(&pool, "SELECT a::text FROM audit_logs a").await;
    let outbox = rows(&pool, "SELECT o::text FROM outbox_jobs o").await;
    // The search is not empty: each flow left its rows.
    for action in [
        "account_created",
        "login",
        "login_failed",
        "password_change",
        "session_revoke",
        "logout",
        "password_reset_requested",
        "password_reset",
        "google_linked",
    ] {
        let action = format!(",portal_auth.{action},");
        assert!(audit.iter().any(|row| row.contains(&action)), "{action}");
    }
    for queue in [
        "confirmation_mail",
        "account_exists_mail",
        "reset_mail",
        "password_changed_mail",
    ] {
        assert!(outbox.iter().any(|row| row.contains(queue)), "{queue}");
    }
    // The capture is not empty: each kind of flow left its request line (L006).
    let log = sink.text();
    for route in [
        "/portal/auth/registrations/confirm",
        "/portal/auth/login",
        "/portal/me/password",
        "/portal/me/sessions/{id}",
        "/portal/auth/logout",
        "/portal/auth/password-resets/confirm",
        "/portal/auth/google/finish",
        "/portal/auth/google/link",
    ] {
        assert!(log.contains(route), "{route}");
    }
    let rows = audit.iter().chain(&outbox).map(String::as_str);
    for line in rows.chain(log.lines()) {
        let line = line.to_lowercase();
        for secret in &run.secrets {
            assert!(!line.contains(&secret.to_lowercase()), "{secret} in {line}");
        }
    }
}
