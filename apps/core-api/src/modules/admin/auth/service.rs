//! Admin auth rules: login, logout, and the signed-in `Account`'s own data.

mod mfa;

use std::{net::IpAddr, sync::Arc, time::Duration};

use secrecy::{ExposeSecret, SecretString};
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{
    authenticate::AdminSession,
    error::AdminAuthError,
    model::{AccountAuth, AccountStatus, FailureOutcome, NewSession, SessionRow},
    repository,
};
use crate::permission::{Actor, Permission};
use platform::{
    audit::{self, AuditEntry},
    auth::{SecretSealer, TokenCodec, password},
    db,
    error::AppError,
    rate_limit::{RateLimit, RateLimitStore, ip_bucket},
};

pub(super) use mfa::{MfaChallenge, VerifyMfaInput};

/// Idle timeout and absolute limit of a session (BR6).
pub(crate) const IDLE_SECS: i64 = 30 * 60;
const ABSOLUTE_SECS: i64 = 8 * 60 * 60;
/// Live sessions per `Account` (BR7).
pub(super) const MAX_LIVE_SESSIONS: i64 = 10;
/// A dead session stays this many days before the purge deletes it (D11).
const SESSION_RETENTION_DAYS: i32 = 30;
/// Wrong passwords before a lock, and the lock time (BR4).
const FAILURE_THRESHOLD: i32 = 5;
const LOCK_SECS: i64 = 15 * 60;
/// Login attempts per client IP and window (BR5).
const IP_LIMIT: u32 = 20;
const IP_WINDOW: Duration = Duration::from_secs(15 * 60);
const IP_SCOPE: &str = "admin_login_ip";
const UNKNOWN_IP_BUCKET: &str = "unknown";
const USER_AGENT_MAX_CHARS: usize = 500;

pub(super) struct LoginInput {
    pub email: String,
    pub password: SecretString,
    /// Client IP from the BFF or the socket (BR13). `None` shares one bucket.
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
}

/// Input of a password change.
pub(super) struct ChangePasswordInput {
    pub current_password: SecretString,
    pub new_password: SecretString,
    /// Email and name of the caller: neither is a password (BR32).
    pub email: String,
    pub name: String,
    /// Client IP from the BFF or the socket (BR13). Every attempt counts in the login bucket (BR15).
    pub ip: Option<IpAddr>,
}

/// One row of the session list. `current` marks the session that made the request.
pub(super) struct SessionListItem {
    pub row: SessionRow,
    pub current: bool,
}

pub(super) struct LoginOutput {
    pub token: String,
    pub expires_at: OffsetDateTime,
}

/// `Debug` hides the token, so a log line or a panic message cannot leak it (S03).
impl std::fmt::Debug for LoginOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginOutput")
            .field("token", &"***")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Result of a right password: a session, or a challenge when a code is still due (BR27).
#[derive(Debug)]
pub(super) enum LoginOutcome {
    SignedIn(LoginOutput),
    MfaRequired(MfaChallenge),
}

#[derive(Clone)]
pub(crate) struct AdminAuthService {
    db: PgPool,
    limiter: Arc<dyn RateLimitStore>,
    tokens: TokenCodec,
    sealer: SecretSealer,
}

impl AdminAuthService {
    pub(crate) fn new(
        db: PgPool,
        limiter: Arc<dyn RateLimitStore>,
        tokens: TokenCodec,
        sealer: SecretSealer,
    ) -> Self {
        Self {
            db,
            limiter,
            tokens,
            sealer,
        }
    }

    /// Checks the password of an Internal Admin. An `Account` with MFA gets a challenge and no
    /// session; the failure counter then waits for the code (BR29).
    ///
    /// Errors: `RateLimited` over the per-IP limit; `LimitStoreUnavailable` when Redis is down;
    /// `InvalidCredentials` for an unknown email, a wrong password, a locked `Account`, or a
    /// suspended one. Every one of those failure paths runs exactly one Argon2id verify (BR3).
    pub(super) async fn login(&self, input: LoginInput) -> Result<LoginOutcome, AdminAuthError> {
        self.check_ip_limit(IP_SCOPE, input.ip).await?;

        let email = input.email.trim().to_lowercase();
        // The verify runs with no transaction, no row lock, and no pooled connection: Argon2 is
        // slow, and holding either across it serializes logins and exhausts the pool (S22).
        let found = repository::find_account_by_email(&self.db, &email).await?;
        let Some(account) = found.filter(is_usable) else {
            password::verify_dummy(input.password).await;
            return Err(AdminAuthError::InvalidCredentials);
        };
        let right = password::verify(input.password.clone(), account.password_hash.clone()).await;
        let rehash = if right && password::needs_rehash(&account.password_hash) {
            Some(password::hash(input.password).await?)
        } else {
            None
        };

        let mut tx = self.db.begin().await?;
        // Lock order (N4): the `Account` row first, then its sessions. The row is checked again:
        // a lock, a suspension, or a password change may have landed during the verify.
        let locked = repository::lock_account_by_id(&mut tx, account.id).await?;
        let Some(current) = locked.filter(|now| is_usable(now) && same_password(now, &account))
        else {
            return Err(AdminAuthError::InvalidCredentials);
        };
        let actor = Actor::new(current.id, [], false);
        if !right {
            record_failure(&mut tx, &actor, "admin_auth.login_failed").await?;
            tx.commit().await?; // the failure count must survive the refused login
            return Err(AdminAuthError::InvalidCredentials);
        }
        if let Some(hash) = rehash {
            repository::rehash_password(&mut *tx, current.id, &account.password_hash, &hash)
                .await?;
        }
        if let Some(challenge) = self.challenge_for(&mut tx, &current).await? {
            tx.commit().await?; // keeps the rehash
            return Ok(LoginOutcome::MfaRequired(challenge));
        }
        repository::record_login(&mut *tx, current.id).await?;
        let session = open_session(&mut tx, &actor, input.ip, input.user_agent, "password").await?;
        tx.commit().await?;
        self.output_of(&session).map(LoginOutcome::SignedIn)
    }

    /// The token of a session that was just stored.
    fn output_of(&self, session: &SessionRow) -> Result<LoginOutput, AdminAuthError> {
        let token = self
            .tokens
            .issue(session.id, session.created_at, session.expires_at)?;
        Ok(LoginOutput {
            token,
            expires_at: session.expires_at,
        })
    }

    /// Checks and hashes a password that another module sets for an `Account` (BR32, admin-accounts,
    /// A02). Run it before the transaction opens (S22).
    pub(crate) async fn hash_password(
        password: SecretString,
        email: &str,
        name: &str,
    ) -> Result<String, platform::auth::PasswordError> {
        password::hash_new(password, &[email, name]).await
    }

    /// Revokes every live session of an `Account` inside the caller's transaction (BR3, BR4 of
    /// admin-accounts). Returns how many sessions ended.
    pub(crate) async fn revoke_all_sessions(
        conn: &mut PgConnection,
        account_id: Uuid,
    ) -> sqlx::Result<u64> {
        repository::revoke_all_sessions(conn, account_id).await
    }

    /// Counts one attempt for the client IP (BR5). Fails closed when the store is down (N5).
    async fn check_ip_limit(&self, scope: &str, ip: Option<IpAddr>) -> Result<(), AdminAuthError> {
        let bucket = ip.map_or_else(|| UNKNOWN_IP_BUCKET.to_owned(), ip_bucket);
        match self
            .limiter
            .hit(scope, &bucket, IP_LIMIT, IP_WINDOW)
            .await?
        {
            RateLimit::Allowed => Ok(()),
            RateLimit::Blocked { retry_after_secs } => {
                Err(AdminAuthError::RateLimited { retry_after_secs })
            }
        }
    }

    /// Turns a bearer token into the caller: verifies the token, then loads the session, the
    /// `Account`, and the permissions in one query. Any failure is `Unauthorized`.
    pub(super) async fn authenticate(&self, token: &str) -> Result<AdminSession, AppError> {
        let claims = self.tokens.verify(token)?;
        let context = repository::load_session_context(&self.db, claims.sid, IDLE_SECS)
            .await
            .map_err(db::app_error)?
            .ok_or(AppError::Unauthorized)?;
        if context.needs_touch
            && let Err(error) = repository::touch_session(&self.db, context.session_id).await
        {
            // A failed touch must not fail the request; the next request tries again.
            tracing::warn!(error = ?error, "could not move last_seen_at");
        }
        let actor = Actor::new(
            context.account_id,
            permissions_of(context.all_permissions, &context.permission_keys),
            false,
        );
        Ok(AdminSession {
            actor,
            session_id: context.session_id,
            context,
        })
    }

    /// Changes the password of the signed-in `Account` and revokes every other session (BR8).
    ///
    /// Every attempt counts in the per-IP login bucket first (BR15, BR5); over the limit the answer
    /// is `RateLimited` and no hash runs, and a failing store is `LimitStoreUnavailable` (N5). A wrong
    /// `current_password` counts toward the same lock as a wrong login. At the lock, and while
    /// locked, the answer is `AccountLocked`. The current password as the new one is
    /// `SamePassword`; a common one is `Password(TooCommon)` (BR32).
    pub(super) async fn change_password(
        &self,
        actor: &Actor,
        session_id: Uuid,
        input: ChangePasswordInput,
    ) -> Result<(), AdminAuthError> {
        self.check_ip_limit(IP_SCOPE, input.ip).await?;
        // As in `login`: verify and hash with no transaction and no row lock held (S22).
        let account = repository::find_account_by_id(&self.db, actor.user_id())
            .await?
            .ok_or(AdminAuthError::AccountNotFound)?;
        if account.locked {
            return Err(locked_error(account.lock_remaining_secs));
        }
        let same = input.current_password.expose_secret() == input.new_password.expose_secret();
        let right = password::verify(input.current_password, account.password_hash.clone()).await;
        if right && same {
            return Err(AdminAuthError::SamePassword);
        }
        let hash = if right {
            Some(password::hash_new(input.new_password, &[&input.email, &input.name]).await?)
        } else {
            None
        };

        let mut tx = self.db.begin().await?;
        // A reset can set the flag after this statement and before the row lock. That is safe: a
        // reset also sets a new hash and `password_changed_at`, so `same_password` refuses below.
        // A refused change writes no guarded column, so it takes no global lock (S22).
        if hash.is_some() {
            repository::lock_super_admins_for_temporary_password(&mut tx, account.id).await?;
        }
        let current = repository::lock_account_by_id(&mut tx, actor.user_id())
            .await?
            .ok_or(AdminAuthError::AccountNotFound)?;
        if current.status != AccountStatus::Active {
            return Err(AdminAuthError::AccountNotFound); // BR10: 401, as for a suspended session
        }
        if current.locked {
            return Err(locked_error(current.lock_remaining_secs));
        }
        if !same_password(&current, &account) {
            // Another change landed during the verify; this one checked an old password.
            return Err(AdminAuthError::WrongCurrentPassword);
        }
        let Some(hash) = hash else {
            let failure =
                record_failure(&mut tx, actor, "admin_auth.password_change_failed").await?;
            tx.commit().await?; // the failure count must survive the refused change
            return Err(if failure.locked_now {
                locked_error(failure.lock_remaining_secs)
            } else {
                AdminAuthError::WrongCurrentPassword
            });
        };

        repository::change_password(&mut tx, account.id, &hash).await?;
        let revoked = repository::revoke_other_sessions(&mut *tx, account.id, session_id).await?;
        let payload = serde_json::json!({ "revoked_other_sessions": revoked });
        record(
            &mut tx,
            actor,
            "admin_auth.password_change",
            account.id,
            Some(payload),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Live sessions of the caller, newest first, at most 10 (BR7).
    pub(super) async fn list_sessions(
        &self,
        actor: &Actor,
        current_session_id: Uuid,
    ) -> Result<Vec<SessionListItem>, AdminAuthError> {
        let rows =
            repository::list_live_sessions(&self.db, actor.user_id(), IDLE_SECS, MAX_LIVE_SESSIONS)
                .await?;
        Ok(rows
            .into_iter()
            .map(|row| SessionListItem {
                current: row.id == current_session_id,
                row,
            })
            .collect())
    }

    /// Revokes one live session of the caller. A session of another `Account`, or one that is
    /// not live, is `SessionNotFound` (S05).
    pub(super) async fn revoke_session(
        &self,
        actor: &Actor,
        session_id: Uuid,
    ) -> Result<(), AdminAuthError> {
        let mut tx = self.db.begin().await?;
        if !repository::revoke_session(&mut *tx, actor.user_id(), session_id).await? {
            return Err(AdminAuthError::SessionNotFound);
        }
        record(
            &mut tx,
            actor,
            "admin_auth.session_revoke",
            session_id,
            None,
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Deletes sessions whose expiry or revocation is more than 30 days old (D11). Safe to repeat
    /// (J03). Returns how many rows went.
    pub(crate) async fn purge_expired_sessions(&self) -> Result<u64, AppError> {
        repository::purge_expired_sessions(&self.db, SESSION_RETENTION_DAYS)
            .await
            .map_err(db::app_error)
    }

    /// Revokes one session of the caller. Repeating it is harmless and writes no second audit row.
    pub(super) async fn logout(
        &self,
        actor: &Actor,
        session_id: Uuid,
    ) -> Result<(), AdminAuthError> {
        let mut tx = self.db.begin().await?;
        if repository::revoke_session(&mut *tx, actor.user_id(), session_id).await? {
            record(&mut tx, actor, "admin_auth.logout", session_id, None).await?;
        }
        tx.commit().await?;
        Ok(())
    }
}

/// The permissions of a Role. `all_permissions` (a system Role) lists every key. Keys the registry does not
/// know are ignored, so removing a key from the code is safe.
pub(super) fn permissions_of(all_permissions: bool, keys: &[String]) -> Vec<Permission> {
    if all_permissions {
        return Permission::ADMIN.to_vec();
    }
    keys.iter()
        .filter_map(|key| Permission::admin_from_key(key))
        .collect()
}

/// An active `Account` that is not locked: the only kind whose password is verified (BR3).
fn is_usable(account: &AccountAuth) -> bool {
    account.status == AccountStatus::Active && !account.locked
}

/// True when no password change landed between the two reads. A rehash keeps the revision.
fn same_password(now: &AccountAuth, verified: &AccountAuth) -> bool {
    now.password_changed_at == verified.password_changed_at
}

/// The answer while an `Account` is locked, with at least one second to wait.
fn locked_error(lock_remaining_secs: i64) -> AdminAuthError {
    AdminAuthError::AccountLocked {
        retry_after_secs: u64::try_from(lock_remaining_secs).unwrap_or(1).max(1),
    }
}

/// Counts one wrong password, audits it as `action`, and audits the lock when this failure
/// reached the threshold (BR4, BR15).
async fn record_failure(
    conn: &mut PgConnection,
    actor: &Actor,
    action: &str,
) -> sqlx::Result<FailureOutcome> {
    let account_id = actor.user_id();
    let failure =
        repository::register_failure(conn, account_id, FAILURE_THRESHOLD, LOCK_SECS).await?;
    record(conn, actor, action, account_id, None).await?;
    if failure.locked_now {
        let payload = serde_json::json!({ "locked_for_secs": LOCK_SECS });
        record(conn, actor, "admin_auth.locked", account_id, Some(payload)).await?;
    }
    Ok(failure)
}

/// Stores the new session, revokes the sessions above the cap (BR7), and audits the login.
async fn open_session(
    conn: &mut PgConnection,
    actor: &Actor,
    ip: Option<IpAddr>,
    user_agent: Option<String>,
    factor: &str,
) -> sqlx::Result<SessionRow> {
    let ip = ip.map(|ip| ip.to_canonical().to_string());
    let user_agent = user_agent
        .map(|agent| agent.chars().take(USER_AGENT_MAX_CHARS).collect::<String>())
        .filter(|agent| !agent.is_empty());
    let session = repository::insert_session(
        conn,
        &NewSession {
            id: Uuid::now_v7(),
            account_id: actor.user_id(),
            ip: ip.as_deref(),
            user_agent: user_agent.as_deref(),
            absolute_secs: ABSOLUTE_SECS,
        },
    )
    .await?;
    repository::revoke_sessions_above(conn, actor.user_id(), MAX_LIVE_SESSIONS).await?;
    let payload = serde_json::json!({ "session_id": session.id, "factor": factor });
    record(
        conn,
        actor,
        "admin_auth.login",
        actor.user_id(),
        Some(payload),
    )
    .await?;
    Ok(session)
}

/// One audit row in the transaction of the change (S02, D03).
async fn record(
    conn: &mut PgConnection,
    actor: &Actor,
    action: &str,
    entity_id: Uuid,
    payload: Option<serde_json::Value>,
) -> sqlx::Result<()> {
    let mut entry = AuditEntry::new(actor, action, entity_id);
    if let Some(payload) = payload {
        entry = entry.with_payload(payload);
    }
    audit::record(&mut *conn, entry).await
}
