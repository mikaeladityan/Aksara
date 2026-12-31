// Helpers for the tests of every feature.
// clippy's allow-unwrap-in-tests covers #[test] fns and #[cfg(test)] items, not these helpers.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a setup failure must abort the test"
)]

pub mod tenants;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, header},
    response::Response,
};
use core_api::{AppState, config::Config};
use platform::auth::{SecretSealer, TokenCodec};
use platform::oidc::CodeExchanger;
use platform::rate_limit::RateLimitStore;
use platform::test_support::count_queries;
pub use platform::{
    rate_limit::fakes::{BrokenStore, FakeStore as MemoryStore},
    test_support::{one_connection_runtime_role_pool, runtime_role_pool},
};
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

/// The password of every seeded admin `Account`.
pub const ADMIN_PASSWORD: &str = "correct horse battery staple";
/// The TOTP secret of every `Account` with MFA that `seed_admin` makes.
pub const ADMIN_TOTP_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
/// The shared secret of the admin BFF in `Config::for_tests`.
pub const BFF_SECRET: &str = "test-only-bff-secret-not-for-production-0000";
/// The Argon2id hash of `ADMIN_PASSWORD`.
pub const ADMIN_PASSWORD_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$YxeDzyLedl4/Er4EX9JPUQ$0Tkcf2j7OksHehdhyWfg1IyD3Uaz+IDzdHhhtgZqPaM";

/// The shared secret of the Portal BFF in `Config::for_tests`.
pub const PORTAL_BFF_SECRET: &str = "test-only-portal-bff-secret-not-for-production";

/// Collects the log output of one test. Give it to `capture_logs` as the writer.
#[derive(Clone, Default)]
pub struct LogSink(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl LogSink {
    pub fn text(&self) -> String {
        let bytes = self.0.lock().map(|out| out.clone()).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

impl std::io::Write for LogSink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut out) = self.0.lock() {
            out.extend_from_slice(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub struct TestApp {
    router: Router,
    tokens: TokenCodec,
    sealer: SecretSealer,
    /// The owner role: fixtures and assertions only.
    pool: PgPool,
    /// The runtime role: the pool of `AppState`.
    app_pool: PgPool,
}

impl TestApp {
    /// Builds the app against the test database and the test Redis (`REDIS_TEST_URL`).
    /// Integration tests need the host Postgres and Redis (README.md → Local setup).
    pub async fn new(pool: PgPool) -> Self {
        Self::with_limiter(pool, std::sync::Arc::new(MemoryStore::default())).await
    }

    /// Same as `new`, with exactly one database connection, for a T09 statement count: a new
    /// connection inside a counted request adds its set-up statement.
    pub async fn with_one_connection(pool: PgPool) -> Self {
        let app_pool = one_connection_runtime_role_pool(&pool).await;
        let limiter = std::sync::Arc::new(MemoryStore::default());
        Self::build((pool, app_pool), limiter, Config::for_tests(), |state| {
            state
        })
        .await
    }

    /// Same as `new`, with another login limit store (for example `BrokenStore`).
    pub async fn with_limiter(pool: PgPool, limiter: std::sync::Arc<dyn RateLimitStore>) -> Self {
        Self::with_config(pool, limiter, Config::for_tests()).await
    }

    /// Same as `with_limiter`, with a changed configuration.
    pub async fn with_config(
        pool: PgPool,
        limiter: std::sync::Arc<dyn RateLimitStore>,
        config: Config,
    ) -> Self {
        let app_pool = runtime_role_pool(&pool);
        Self::build((pool, app_pool), limiter, config, |state| state).await
    }

    /// Same as `new`, with a fake Google behind the client of the configuration.
    pub async fn with_google(
        pool: PgPool,
        config: Config,
        exchanger: std::sync::Arc<dyn CodeExchanger>,
    ) -> Self {
        let limiter = std::sync::Arc::new(MemoryStore::default());
        let app_pool = runtime_role_pool(&pool);
        Self::build((pool, app_pool), limiter, config, |state| {
            state.with_code_exchanger(exchanger)
        })
        .await
    }

    async fn build(
        (pool, app_pool): (PgPool, PgPool),
        limiter: std::sync::Arc<dyn RateLimitStore>,
        config: Config,
        change: impl FnOnce(AppState) -> AppState,
    ) -> Self {
        let sealer = config.mfa_sealer().unwrap();
        let redis = apalis_redis::connect(config.redis_url.expose_secret())
            .await
            .unwrap(); // same call as the binaries
        let state = AppState::new(app_pool.clone(), redis, config)
            .unwrap()
            .with_login_limiter(limiter);
        let state = change(state);
        let tokens = state.tokens().clone();
        Self {
            router: core_api::app(state),
            tokens,
            sealer,
            pool,
            app_pool,
        }
    }

    /// The pool of the app (role `aksara_app`). A test closes it to take the database away
    /// from the app; the owner pool stays open.
    pub fn app_pool(&self) -> &PgPool {
        &self.app_pool
    }

    /// Inserts an active `Account` with MFA whose password is `ADMIN_PASSWORD`, on the system Role
    /// (`all_permissions`) or on a Role with these raw permission key rows. Returns the `Account` id.
    pub async fn seed_admin(&self, email: &str, all_permissions: bool, keys: &[&str]) -> Uuid {
        let account = self
            .seed_admin_without_mfa(email, all_permissions, keys)
            .await;
        self.enroll(account).await;
        account
    }

    /// Turns MFA on with `ADMIN_TOTP_SECRET`.
    pub async fn enroll(&self, account: Uuid) {
        let secret = SecretString::from(ADMIN_TOTP_SECRET.to_owned());
        let sealed = self
            .sealer
            .seal(&format!("admin-mfa-secret:{account}"), &secret)
            .unwrap();
        sqlx::query("INSERT INTO admin_mfa_credentials (account_id, secret_encrypted, key_id, confirmed_at) VALUES ($1, $2, $3, now())")
            .bind(account)
            .bind(sealed.value)
            .bind(sealed.key_id)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    /// Stores a new recovery code for the `Account` and returns it. A TOTP code works once per 30 s, so a
    /// test that signs in often uses these.
    pub async fn recovery_code(&self, email: &str) -> String {
        let id = Uuid::now_v7().simple().to_string().to_uppercase();
        let code: String = id.chars().rev().take(16).collect();
        sqlx::query("INSERT INTO admin_mfa_recovery_codes (id, account_id, code_hash) SELECT $1, id, $2 FROM admin_accounts WHERE email = $3")
            .bind(Uuid::now_v7())
            .bind(Sha256::digest(code.as_bytes()).to_vec())
            .bind(email)
            .execute(&self.pool)
            .await
            .unwrap();
        code
    }

    /// The same `Account` before its enrollment: only the enrollment routes answer (BR26). With
    /// `all_permissions` it sits on the system Role, which holds no key row. Otherwise on the Role
    /// "Division of <email>" x "Operator".
    pub async fn seed_admin_without_mfa(
        &self,
        email: &str,
        all_permissions: bool,
        keys: &[&str],
    ) -> Uuid {
        let role = if all_permissions {
            self.seed_system_role().await
        } else {
            self.seed_role(&format!("Division of {email}"), "Operator")
                .await
        };
        for key in keys {
            sqlx::query(
                "INSERT INTO admin_role_permissions (role_id, permission_key) VALUES ($1, $2)",
            )
            .bind(role)
            .bind(key)
            .execute(&self.pool)
            .await
            .unwrap();
        }
        let account = Uuid::now_v7();
        sqlx::query("INSERT INTO admin_accounts (id, role_id, email, name, password_hash) VALUES ($1, $2, $3, 'Test Admin', $4)")
            .bind(account)
            .bind(role)
            .bind(email)
            .bind(ADMIN_PASSWORD_HASH)
            .execute(&self.pool)
            .await
            .unwrap();
        account
    }

    /// The Role of a top Division and a normal Position, made when missing.
    pub async fn seed_role(&self, division: &str, position: &str) -> Uuid {
        sqlx::query("INSERT INTO admin_divisions (id, name) VALUES ($1, $2) ON CONFLICT (parent_id, lower(name)) DO NOTHING")
            .bind(Uuid::now_v7())
            .bind(division)
            .execute(&self.pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO admin_positions (id, name, rank) SELECT $1, $2, COALESCE(max(rank), 0) + 1 FROM admin_positions ON CONFLICT (lower(name)) DO NOTHING")
            .bind(Uuid::now_v7())
            .bind(position)
            .execute(&self.pool)
            .await
            .unwrap();
        self.role_of_pair(division, position).await
    }

    async fn seed_system_role(&self) -> Uuid {
        sqlx::query("INSERT INTO admin_divisions (id, name, is_system) VALUES ($1, 'System', true) ON CONFLICT (parent_id, lower(name)) DO NOTHING")
            .bind(Uuid::now_v7())
            .execute(&self.pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO admin_positions (id, name, is_system) VALUES ($1, 'Super Admin', true) ON CONFLICT (lower(name)) DO NOTHING")
            .bind(Uuid::now_v7())
            .execute(&self.pool)
            .await
            .unwrap();
        self.role_of_pair("System", "Super Admin").await
    }

    async fn role_of_pair(&self, division: &str, position: &str) -> Uuid {
        sqlx::query("INSERT INTO admin_roles (id, division_id, position_id) SELECT $1, d.id, p.id FROM admin_divisions d, admin_positions p WHERE d.name = $2 AND p.name = $3 ON CONFLICT (division_id, position_id) DO NOTHING")
            .bind(Uuid::now_v7())
            .bind(division)
            .bind(position)
            .execute(&self.pool)
            .await
            .unwrap();
        sqlx::query_scalar("SELECT r.id FROM admin_roles r JOIN admin_divisions d ON d.id = r.division_id JOIN admin_positions p ON p.id = r.position_id WHERE d.name = $1 AND p.name = $2")
            .bind(division)
            .bind(position)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// Inserts a live session of `account` and returns its access token (the request helpers add
    /// `Bearer`), made without going through login.
    pub async fn session_token(&self, account: Uuid) -> String {
        let session = Uuid::now_v7();
        sqlx::query("INSERT INTO admin_sessions (id, account_id, expires_at) VALUES ($1, $2, now() + interval '8 hours')")
            .bind(session)
            .bind(account)
            .execute(&self.pool)
            .await
            .unwrap();
        let now = time::OffsetDateTime::now_utc();
        self.tokens
            .issue(session, now, now + time::Duration::hours(8))
            .unwrap()
    }

    /// `seed_admin` plus `session_token`.
    pub async fn admin_token(&self, email: &str, all_permissions: bool, keys: &[&str]) -> String {
        let account = self.seed_admin(email, all_permissions, keys).await;
        self.session_token(account).await
    }

    /// Inserts a Portal account whose password is `ADMIN_PASSWORD`, or none when `with_password`
    /// is false (an account that came from Google).
    pub async fn seed_portal_account(&self, email: &str, with_password: bool) -> Uuid {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO portal_accounts (id, email, name, password_hash, password_changed_at)
             VALUES ($1, $2, 'Budi', $3, CASE WHEN $3 IS NULL THEN NULL ELSE now() END)",
        )
        .bind(id)
        .bind(email)
        .bind(with_password.then_some(ADMIN_PASSWORD_HASH))
        .execute(&self.pool)
        .await
        .unwrap();
        id
    }

    /// Inserts a live Portal session of `account` and returns its access token, without a login.
    pub async fn portal_token(&self, account: Uuid) -> String {
        let session = Uuid::now_v7();
        sqlx::query("INSERT INTO portal_sessions (id, account_id, expires_at) VALUES ($1, $2, now() + interval '7 days')")
            .bind(session)
            .bind(account)
            .execute(&self.pool)
            .await
            .unwrap();
        let now = time::OffsetDateTime::now_utc();
        self.tokens
            .issue_portal_session(session, now, now + time::Duration::days(7))
            .unwrap()
    }

    /// The database of the app, for the arrange and assert steps of a test.
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// The token codec of the app, to read sealed link secrets in tests.
    pub fn tokens(&self) -> &TokenCodec {
        &self.tokens
    }

    pub async fn count(&self, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(&self.pool).await.unwrap()
    }

    /// Revokes every session in the database, like a logout of everybody.
    pub async fn revoke_all_sessions(&self) {
        sqlx::query("UPDATE admin_sessions SET revoked_at = now()")
            .execute(&self.pool)
            .await
            .unwrap();
    }

    pub async fn get(&self, uri: &str, token: Option<&str>) -> Response {
        self.send(
            request(Method::GET, uri, token)
                .body(Body::empty())
                .unwrap(),
        )
        .await
    }

    pub async fn delete(&self, uri: &str, token: Option<&str>) -> Response {
        self.send(
            request(Method::DELETE, uri, token)
                .body(Body::empty())
                .unwrap(),
        )
        .await
    }

    pub async fn post_json(
        &self,
        uri: &str,
        token: Option<&str>,
        body: &serde_json::Value,
    ) -> Response {
        self.send(json(Method::POST, uri, token, body)).await
    }

    pub async fn put_json(
        &self,
        uri: &str,
        token: Option<&str>,
        body: &serde_json::Value,
    ) -> Response {
        self.send(json(Method::PUT, uri, token, body)).await
    }

    pub async fn patch_json(
        &self,
        uri: &str,
        token: Option<&str>,
        body: &serde_json::Value,
    ) -> Response {
        self.send(json(Method::PATCH, uri, token, body)).await
    }

    /// Sends a raw request, for cases the JSON helpers cannot build (headers, oversized bodies).
    pub async fn send(&self, req: Request<Body>) -> Response {
        self.router.clone().oneshot(req).await.unwrap()
    }
}

/// `count_queries` for a request of `app` (T09). It refuses an app whose pool can open a second
/// connection, because that connection adds its set-up statements to the count (L016).
pub async fn count_statements<F: Future>(app: &TestApp, fut: F) -> (F::Output, usize) {
    assert_eq!(
        app.app_pool().options().get_max_connections(),
        1,
        "a statement count needs an app from TestApp::with_one_connection"
    );
    count_queries(fut).await
}

fn request(method: Method, uri: &str, token: Option<&str>) -> axum::http::request::Builder {
    let builder = Request::builder().method(method).uri(uri);
    match token {
        Some(token) => builder.header(header::AUTHORIZATION, format!("Bearer {token}")),
        None => builder,
    }
}

fn json(method: Method, uri: &str, token: Option<&str>, body: &serde_json::Value) -> Request<Body> {
    request(method, uri, token)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

pub async fn body_json(res: Response) -> serde_json::Value {
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}
