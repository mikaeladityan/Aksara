//! Fixtures for the admin_auth tests. Test only.

use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{NewAccount, NewSession},
    repository::{ensure_system_role, insert_account, insert_session},
};

pub(crate) const TEST_PASSWORD: &str = "correct horse battery staple";
/// Argon2id hash of `TEST_PASSWORD` with the current parameters. Made once; tests do not hash.
pub(crate) const TEST_PASSWORD_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$YxeDzyLedl4/Er4EX9JPUQ$0Tkcf2j7OksHehdhyWfg1IyD3Uaz+IDzdHhhtgZqPaM";

/// The rows of one seeded `Account`.
#[derive(Debug, Clone)]
pub(crate) struct Seed {
    pub position_id: Uuid,
    pub role_id: Uuid,
    pub account_id: Uuid,
    pub email: String,
}

/// The Role of the pair, made with its Division (a top one when new) and its Position (at the last rank) when
/// they are missing.
pub(crate) async fn seed_role(pool: &PgPool, division: &str, position: &str) -> Uuid {
    sqlx::query(
        "INSERT INTO admin_divisions (id, name)
         SELECT $1, $2 WHERE NOT EXISTS (SELECT 1 FROM admin_divisions WHERE lower(name) = lower($2))",
    )
    .bind(Uuid::now_v7())
    .bind(division)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO admin_positions (id, name, rank)
         SELECT $1, $2, COALESCE(max(rank), 0) + 1 FROM admin_positions
         ON CONFLICT (lower(name)) DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(position)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO admin_roles (id, division_id, position_id)
         SELECT $1, d.id, p.id FROM admin_divisions d, admin_positions p
          WHERE lower(d.name) = lower($2) AND lower(p.name) = lower($3)
         ON CONFLICT (division_id, position_id) DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(division)
    .bind(position)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "SELECT r.id FROM admin_roles r
           JOIN admin_divisions d ON d.id = r.division_id
           JOIN admin_positions p ON p.id = r.position_id
          WHERE lower(d.name) = lower($1) AND lower(p.name) = lower($2)",
    )
    .bind(division)
    .bind(position)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// An active `Account` whose password is `TEST_PASSWORD`. With `all_permissions` it sits on the system
/// Role, which takes no keys. Otherwise: Division "Platform", a Position named after the email, their
/// Role, and `keys` as raw permission rows.
pub(crate) async fn seed_account(
    pool: &PgPool,
    email: &str,
    keys: &[&str],
    all_permissions: bool,
) -> Seed {
    let role_id = if all_permissions {
        let mut tx = pool.begin().await.unwrap();
        let role_id = ensure_system_role(&mut tx).await.unwrap().unwrap();
        tx.commit().await.unwrap();
        role_id
    } else {
        seed_role(pool, "Platform", &format!("Position of {email}")).await
    };
    for key in keys {
        sqlx::query("INSERT INTO admin_role_permissions (role_id, permission_key) VALUES ($1, $2)")
            .bind(role_id)
            .bind(key)
            .execute(pool)
            .await
            .unwrap();
    }
    let position_id: Uuid = sqlx::query_scalar("SELECT position_id FROM admin_roles WHERE id = $1")
        .bind(role_id)
        .fetch_one(pool)
        .await
        .unwrap();
    let account_id = Uuid::now_v7();
    let mut conn = pool.acquire().await.unwrap();
    insert_account(
        &mut conn,
        &NewAccount {
            id: account_id,
            role_id,
            email,
            name: "Test Admin",
            password_hash: TEST_PASSWORD_HASH,
        },
    )
    .await
    .unwrap();
    Seed {
        position_id,
        role_id,
        account_id,
        email: email.to_owned(),
    }
}

/// An untouched Super Admin. The BR6 trigger refuses a status change while no Super Admin
/// exists, so a test that suspends an `Account` seeds this one first.
pub(crate) async fn seed_spare_super_admin(pool: &PgPool) -> Seed {
    seed_account(pool, "spare-root@example.com", &[], true).await
}

/// A live session of 8 hours.
pub(crate) async fn seed_session(pool: &PgPool, account_id: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    let mut conn = pool.acquire().await.unwrap();
    insert_session(
        &mut conn,
        &NewSession {
            id,
            account_id,
            ip: None,
            user_agent: None,
            absolute_secs: 8 * 3600,
        },
    )
    .await
    .unwrap();
    id
}

/// Moves a session into the past. `created_ago`, `last_seen_ago`, and `expires_in` are SQL
/// intervals such as `'3 hours'`; `expires_in` may be negative (`'-1 hour'`). The table checks keep the
/// order `created_at <= last_seen_at` and `expires_at > created_at`.
pub(crate) async fn age_session(
    pool: &PgPool,
    session_id: Uuid,
    created_ago: &str,
    last_seen_ago: &str,
    expires_in: &str,
) {
    sqlx::query(
        "UPDATE admin_sessions
            SET created_at = now() - $2::interval,
                last_seen_at = now() - $3::interval,
                expires_at = now() + $4::interval
          WHERE id = $1",
    )
    .bind(session_id)
    .bind(created_ago)
    .bind(last_seen_ago)
    .bind(expires_in)
    .execute(pool)
    .await
    .unwrap();
}

// ---- service fixtures ----

use std::sync::Arc;

use secrecy::SecretString;

use argon2::{Algorithm, Argon2, Params, Version, password_hash::PasswordHasher};

use super::{
    mfa::{code_at, new_secret},
    service::{AdminAuthService, LoginOutcome, LoginOutput},
};
use crate::config::Config;
pub(crate) use platform::rate_limit::fakes::{BrokenStore, FakeStore};
use platform::{
    auth::{SecretSealer, TokenCodec},
    rate_limit::RateLimitStore,
};

pub(crate) fn tokens() -> TokenCodec {
    TokenCodec::new(&Config::for_tests().token_key).unwrap()
}

pub(crate) fn sealer() -> SecretSealer {
    Config::for_tests().mfa_sealer().unwrap()
}

/// Turns MFA on for an `Account` and returns its TOTP secret.
pub(crate) async fn enroll(pool: &PgPool, account_id: Uuid) -> SecretString {
    let secret = new_secret().unwrap();
    let mut conn = pool.acquire().await.unwrap();
    AdminAuthService::seed_confirmed_mfa(&mut conn, &sealer(), account_id, &secret)
        .await
        .unwrap();
    secret
}

/// The code of now plus `steps` of 30 s. A test that needs two codes uses the steps -1, 0, and 1.
pub(crate) fn code(secret: &SecretString, steps: i64) -> SecretString {
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    SecretString::from(code_at(secret, now + steps * 30))
}

impl LoginOutcome {
    /// The session of an `Account` without MFA.
    pub(crate) fn signed_in(self) -> LoginOutput {
        match self {
            Self::SignedIn(output) => output,
            Self::MfaRequired(_) => panic!("a code is still due"),
        }
    }
}

pub(crate) fn service(pool: &PgPool) -> AdminAuthService {
    AdminAuthService::new(
        pool.clone(),
        Arc::new(FakeStore::default()),
        tokens(),
        sealer(),
    )
}

pub(crate) fn service_with_store(
    pool: &PgPool,
    store: Arc<dyn RateLimitStore>,
) -> AdminAuthService {
    AdminAuthService::new(pool.clone(), store, tokens(), sealer())
}

pub(crate) fn service_with_sealer(pool: &PgPool, sealer: SecretSealer) -> AdminAuthService {
    AdminAuthService::new(
        pool.clone(),
        Arc::new(FakeStore::default()),
        tokens(),
        sealer,
    )
}

/// An Argon2id hash of `TEST_PASSWORD` with weaker parameters than the current ones.
pub(crate) fn weak_hash_of_test_password() -> String {
    let params = Params::new(4_096, 1, 1, None).unwrap();
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password(TEST_PASSWORD.as_bytes())
        .unwrap()
        .to_string()
}
