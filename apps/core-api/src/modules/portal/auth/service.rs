//! Portal sign-in rules: sign-in, sign-out, and the own sessions and password.

mod google;
mod links;

use std::{net::IpAddr, sync::Arc, time::Duration};

use secrecy::{ExposeSecret, SecretString};
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

pub(super) use google::{FinishGoogleInput, GoogleOutcome, LinkGoogleInput};
pub(super) use links::{ConfirmRegistrationInput, ResetPasswordInput, StartRegistrationInput};

use super::{
    authenticate::PortalSession,
    error::PortalAuthError,
    google::GoogleSignIn,
    model::{AccountAuth, FailureOutcome, NewSession, SessionRow},
    repository,
};
use platform::{
    audit::{self, AuditEntry},
    auth::{Actor, TokenCodec, password},
    db,
    error::AppError,
    oidc::CodeExchanger,
    rate_limit::{RateLimit, RateLimitStore, ip_bucket},
};

/// A Portal account holds no permission key: each handler works on the own account only (S01).
pub(super) type PortalActor = Actor<()>;

/// A session ends after this time without activity, and at the latest after the absolute time
/// (BR9).
const IDLE_SECS: i64 = 12 * 60 * 60;
const ABSOLUTE_SECS: i64 = 7 * 24 * 60 * 60;
/// A dead session stays this many days before the purge deletes it (D11).
const SESSION_RETENTION_DAYS: i32 = 30;
/// Live sessions per account (BR10).
const MAX_LIVE_SESSIONS: i64 = 10;
/// Wrong passwords before a lock, and the lock time (BR8).
const FAILURE_THRESHOLD: i32 = 5;
const LOCK_SECS: i64 = 15 * 60;
/// Sign-in attempts per client address and window. High, because a school shares one (BR22).
const IP_LIMIT: u32 = 100;
const IP_WINDOW: Duration = Duration::from_secs(15 * 60);
const IP_SCOPE: &str = "portal_login_ip";
/// Requests that send a mail, per client address and window: a second bucket (BR22).
const MAIL_IP_LIMIT: u32 = 60;
const MAIL_IP_WINDOW: Duration = Duration::from_secs(60 * 60);
const MAIL_IP_SCOPE: &str = "portal_mail_ip";
const UNKNOWN_IP_BUCKET: &str = "unknown";
const USER_AGENT_MAX_CHARS: usize = 500;

/// Where a request comes from: stored with a new session.
#[derive(Debug, Clone, Default)]
pub(super) struct Client {
    /// Client IP from the BFF or the socket. `None` shares one bucket.
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
}

pub(super) struct LoginInput {
    pub email: String,
    pub password: SecretString,
    pub client: Client,
}

pub(super) struct ChangePasswordInput {
    pub current_password: SecretString,
    pub new_password: SecretString,
    /// Email and name of the caller: neither is a password (BR6).
    pub email: String,
    pub name: String,
    pub ip: Option<IpAddr>,
}

/// One row of the session list. `current` marks the session that made the request.
pub(super) struct SessionListItem {
    pub row: SessionRow,
    pub current: bool,
}

pub(super) struct SignedIn {
    pub token: String,
    pub expires_at: OffsetDateTime,
}

/// `Debug` hides the token (S03).
impl std::fmt::Debug for SignedIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignedIn")
            .field("token", &"***")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

#[derive(Clone)]
pub(crate) struct PortalAuthService {
    db: PgPool,
    limiter: Arc<dyn RateLimitStore>,
    tokens: TokenCodec,
    /// The shortest answer time of a request that sends a mail (AB2).
    min_mail_answer: Duration,
    /// `None` when Google sign-in is off (ADR 0021).
    google: Option<GoogleSignIn>,
}

impl PortalAuthService {
    pub(crate) fn new(
        db: PgPool,
        limiter: Arc<dyn RateLimitStore>,
        tokens: TokenCodec,
        min_mail_answer: Duration,
        google: Option<GoogleSignIn>,
    ) -> Self {
        Self {
            db,
            limiter,
            tokens,
            min_mail_answer,
            google,
        }
    }

    /// The same service with another limit store, for tests.
    pub(crate) fn with_limiter(mut self, limiter: Arc<dyn RateLimitStore>) -> Self {
        self.limiter = limiter;
        self
    }

    /// The same service with another Google token endpoint, for tests. No effect when Google is
    /// off.
    pub(crate) fn with_code_exchanger(mut self, exchanger: Arc<dyn CodeExchanger>) -> Self {
        self.google = self.google.map(|google| google.with_exchanger(exchanger));
        self
    }

    /// Starts a session for a right email and password.
    ///
    /// Errors: `RateLimited` over the limit of the client address; `LimitStoreUnavailable` when
    /// Redis is down; `InvalidCredentials` for an unknown email, a wrong password, a locked
    /// account, or an account without a password. Each of them costs one Argon2id verify (BR7).
    pub(super) async fn login(&self, input: LoginInput) -> Result<SignedIn, PortalAuthError> {
        self.check_ip_limit(input.client.ip).await?;

        let email = input.email.trim().to_lowercase();
        // The verify runs with no transaction, no row lock, and no pooled connection (S22).
        let found = repository::find_account_by_email(&self.db, &email).await?;
        let Some((account, stored)) = found.and_then(usable) else {
            password::verify_dummy(input.password).await;
            return Err(PortalAuthError::InvalidCredentials);
        };
        let right = password::verify(input.password.clone(), stored.clone()).await;
        let rehash = if right && password::needs_rehash(&stored) {
            Some(password::hash(input.password).await?)
        } else {
            None
        };

        let mut tx = self.db.begin().await?;
        // The row is checked again: a lock or a password change may have landed meanwhile.
        let current = repository::lock_account_by_id(&mut tx, account.id)
            .await?
            .filter(|now| !now.locked && same_password(now, &account))
            .ok_or(PortalAuthError::InvalidCredentials)?;
        let actor = PortalActor::new(current.id, [], false);
        if !right {
            record_failure(&mut tx, &actor, "portal_auth.login_failed").await?;
            tx.commit().await?; // the failure count must survive the refused sign-in
            return Err(PortalAuthError::InvalidCredentials);
        }
        if let Some(hash) = rehash {
            repository::rehash_password(&mut *tx, current.id, &stored, &hash).await?;
        }
        repository::record_login(&mut *tx, current.id).await?;
        let session = open_session(&mut tx, &actor, &input.client, "password").await?;
        tx.commit().await?;
        self.signed_in(&session)
    }

    /// Deletes the rows past their limit (D11, BR24). Returns the count. Each table is one
    /// statement, so a repeated or a partial run is safe (J03).
    pub(crate) async fn purge_expired(&self) -> Result<u64, AppError> {
        repository::purge_expired(&self.db, SESSION_RETENTION_DAYS)
            .await
            .map_err(db::app_error)
    }

    /// Makes a Lembaga the active one of this session and of the next sign-in (BR15), inside the
    /// transaction of the change that causes it. The caller checked the membership; only this
    /// module writes `portal_sessions` and `portal_accounts`.
    pub(crate) async fn set_active_tenant(
        &self,
        conn: &mut PgConnection,
        session: &PortalSession,
        tenant_id: Uuid,
    ) -> sqlx::Result<()> {
        repository::set_active_tenant(conn, session.account_id(), session.session_id(), tenant_id)
            .await
    }

    /// Ends the pointer of one account to a Lembaga, after a leave or a removal, inside the
    /// transaction of that change.
    pub(crate) async fn clear_active_tenant(
        &self,
        conn: &mut PgConnection,
        account_id: Uuid,
        tenant_id: Uuid,
    ) -> sqlx::Result<()> {
        repository::clear_active_tenant(conn, account_id, tenant_id).await
    }

    /// Ends every pointer to a Lembaga, at its close, inside the transaction of that change.
    pub(crate) async fn clear_tenant_pointers(
        &self,
        conn: &mut PgConnection,
        tenant_id: Uuid,
    ) -> sqlx::Result<()> {
        repository::clear_tenant_pointers(conn, tenant_id).await
    }

    /// Turns a bearer token into the caller. Any failure is `Unauthorized`.
    pub(super) async fn authenticate(&self, token: &str) -> Result<PortalSession, AppError> {
        let claims = self.tokens.verify_portal_session(token)?;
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
        Ok(PortalSession {
            actor: PortalActor::new(context.account_id, [], false),
            session_id: context.session_id,
            context,
        })
    }

    /// Ends the session of the caller. Repeating it writes no second audit row.
    pub(super) async fn logout(
        &self,
        actor: &PortalActor,
        session_id: Uuid,
    ) -> Result<(), PortalAuthError> {
        let mut tx = self.db.begin().await?;
        if repository::revoke_session(&mut *tx, actor.user_id(), session_id).await? {
            record(&mut tx, actor, "portal_auth.logout", session_id, None).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Changes the password of the caller and ends every other session (BR23).
    ///
    /// Errors: `RateLimited` and `LimitStoreUnavailable` as for a sign-in; `NoPassword` for an
    /// account that came from Google; `WrongCurrentPassword`, which counts for the lock (BR8);
    /// `AccountLocked`; `SamePassword`; `Password(TooCommon)`.
    pub(super) async fn change_password(
        &self,
        actor: &PortalActor,
        session_id: Uuid,
        input: ChangePasswordInput,
    ) -> Result<(), PortalAuthError> {
        self.check_ip_limit(input.ip).await?;
        // As in `login`: verify and hash with no transaction and no row lock held (S22).
        let account = repository::find_account_by_id(&self.db, actor.user_id())
            .await?
            .ok_or(PortalAuthError::AccountNotFound)?;
        let Some(stored) = account.password_hash.clone() else {
            return Err(PortalAuthError::NoPassword);
        };
        if account.locked {
            return Err(locked_error(account.lock_remaining_secs));
        }
        let same = input.current_password.expose_secret() == input.new_password.expose_secret();
        let right = password::verify(input.current_password, stored).await;
        if right && same {
            return Err(PortalAuthError::SamePassword);
        }
        let hash = if right {
            Some(password::hash_new(input.new_password, &[&input.email, &input.name]).await?)
        } else {
            None
        };

        let mut tx = self.db.begin().await?;
        let current = repository::lock_account_by_id(&mut tx, actor.user_id())
            .await?
            .ok_or(PortalAuthError::AccountNotFound)?;
        if current.locked {
            return Err(locked_error(current.lock_remaining_secs));
        }
        if !same_password(&current, &account) {
            // Another change landed during the verify; this one checked an old password.
            return Err(PortalAuthError::WrongCurrentPassword);
        }
        let Some(hash) = hash else {
            let failure =
                record_failure(&mut tx, actor, "portal_auth.password_change_failed").await?;
            tx.commit().await?; // the failure count must survive the refused change
            return Err(if failure.locked_now {
                locked_error(failure.lock_remaining_secs)
            } else {
                PortalAuthError::WrongCurrentPassword
            });
        };

        repository::set_password(&mut *tx, account.id, &hash).await?;
        repository::delete_password_reset_of(&mut tx, account.id).await?;
        let revoked = repository::revoke_other_sessions(&mut *tx, account.id, session_id).await?;
        let payload = serde_json::json!({ "revoked_other_sessions": revoked });
        let action = "portal_auth.password_change";
        record(&mut tx, actor, action, account.id, Some(payload)).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Live sessions of the caller, newest first, at most 10 (BR10).
    pub(super) async fn list_sessions(
        &self,
        actor: &PortalActor,
        current_session_id: Uuid,
    ) -> Result<Vec<SessionListItem>, PortalAuthError> {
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

    /// Ends one live session of the caller.
    ///
    /// Errors: `SessionNotFound` for a session of another account or one that is not live (S05).
    pub(super) async fn revoke_session(
        &self,
        actor: &PortalActor,
        session_id: Uuid,
    ) -> Result<(), PortalAuthError> {
        let mut tx = self.db.begin().await?;
        if !repository::revoke_session(&mut *tx, actor.user_id(), session_id).await? {
            return Err(PortalAuthError::SessionNotFound);
        }
        record(
            &mut tx,
            actor,
            "portal_auth.session_revoke",
            session_id,
            None,
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The token of a session that was just stored.
    fn signed_in(&self, session: &SessionRow) -> Result<SignedIn, PortalAuthError> {
        let token =
            self.tokens
                .issue_portal_session(session.id, session.created_at, session.expires_at)?;
        Ok(SignedIn {
            token,
            expires_at: session.expires_at,
        })
    }

    /// Counts one attempt for the client address (BR22). Fails closed when the store is down.
    async fn check_ip_limit(&self, ip: Option<IpAddr>) -> Result<(), PortalAuthError> {
        self.count_attempt(IP_SCOPE, ip, IP_LIMIT, IP_WINDOW).await
    }

    async fn count_attempt(
        &self,
        scope: &str,
        ip: Option<IpAddr>,
        limit: u32,
        window: Duration,
    ) -> Result<(), PortalAuthError> {
        let bucket = ip.map_or_else(|| UNKNOWN_IP_BUCKET.to_owned(), ip_bucket);
        match self.limiter.hit(scope, &bucket, limit, window).await? {
            RateLimit::Allowed => Ok(()),
            RateLimit::Blocked { retry_after_secs } => {
                Err(PortalAuthError::RateLimited { retry_after_secs })
            }
        }
    }
}

/// The account and its hash, when a password can be checked: it has one and is not locked (BR7).
fn usable(account: AccountAuth) -> Option<(AccountAuth, String)> {
    if account.locked {
        return None;
    }
    let hash = account.password_hash.clone()?;
    Some((account, hash))
}

/// True when no password change landed between the two reads. A rehash keeps the revision.
fn same_password(now: &AccountAuth, verified: &AccountAuth) -> bool {
    now.password_changed_at == verified.password_changed_at
}

/// The answer while an account is locked, with at least one second to wait.
fn locked_error(lock_remaining_secs: i64) -> PortalAuthError {
    PortalAuthError::AccountLocked {
        retry_after_secs: u64::try_from(lock_remaining_secs).unwrap_or(1).max(1),
    }
}

/// Counts one wrong password, audits it as `action`, and audits the lock it caused (BR8).
async fn record_failure(
    conn: &mut PgConnection,
    actor: &PortalActor,
    action: &str,
) -> sqlx::Result<FailureOutcome> {
    let account_id = actor.user_id();
    let failure =
        repository::register_failure(conn, account_id, FAILURE_THRESHOLD, LOCK_SECS).await?;
    record(conn, actor, action, account_id, None).await?;
    if failure.locked_now {
        let payload = serde_json::json!({ "locked_for_secs": LOCK_SECS });
        let locked = "portal_auth.locked";
        record(conn, actor, locked, account_id, Some(payload)).await?;
    }
    Ok(failure)
}

/// Stores the new session, ends the sessions above the cap (BR10), and audits the sign-in in one row
/// that names the ended sessions (S02). The
/// caller holds the lock of the account row. `method` says how the person proved the account.
async fn open_session(
    conn: &mut PgConnection,
    actor: &PortalActor,
    client: &Client,
    method: &str,
) -> sqlx::Result<SessionRow> {
    let ip = client.ip.map(|ip| ip.to_canonical().to_string());
    let user_agent = client
        .user_agent
        .as_deref()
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
    let ended = repository::revoke_sessions_above(conn, actor.user_id(), MAX_LIVE_SESSIONS).await?;
    let mut payload = serde_json::json!({ "session_id": session.id, "method": method });
    if !ended.is_empty()
        && let Some(fields) = payload.as_object_mut()
    {
        fields.insert("ended_session_ids".to_owned(), serde_json::json!(ended));
    }
    let action = "portal_auth.login";
    record(conn, actor, action, actor.user_id(), Some(payload)).await?;
    Ok(session)
}

/// One audit row in the transaction of the change (S02, D03). No email and no name.
async fn record(
    conn: &mut PgConnection,
    actor: &PortalActor,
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
