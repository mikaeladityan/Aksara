//! The second factor of an Internal Admin: the code step of a sign-in, the enrollment, and the
//! recovery codes (BR26 to BR31, ADR 0014).

use std::net::IpAddr;

use platform::auth::MfaChallengeClaims;
use secrecy::{ExposeSecret, SecretString};
use sqlx::{PgConnection, Postgres, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;

use super::{AdminAuthService, LoginOutput, locked_error, open_session, record, record_failure};
use crate::{
    modules::admin::auth::{
        error::AdminAuthError,
        mfa::{self, TypedCode},
        model::{AccountAuth, AccountStatus},
        repository::{
            self,
            mfa::{self as mfa_repository, MfaCredential},
        },
    },
    permission::Actor,
};

/// Life of a challenge (BR27).
const CHALLENGE_LIFE: time::Duration = time::Duration::minutes(5);
/// Code attempts per client IP and window. The counter is apart from the password one.
const MFA_IP_SCOPE: &str = "admin_mfa_ip";

/// The answer to a right password when a code is still due. It opens nothing.
pub(in crate::modules::admin::auth) struct MfaChallenge {
    pub token: String,
    pub expires_at: OffsetDateTime,
}

/// `Debug` hides the token (S03).
impl std::fmt::Debug for MfaChallenge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MfaChallenge { *** }")
    }
}

pub(in crate::modules::admin::auth) struct VerifyMfaInput {
    pub challenge_token: String,
    pub code: SecretString,
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
}

/// A new secret for the authenticator app. Shown once.
pub(in crate::modules::admin::auth) struct Enrollment {
    pub secret: SecretString,
    pub otpauth_uri: SecretString,
}

/// What a typed code proved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Proof {
    Totp,
    Recovery,
}

impl Proof {
    const fn name(self) -> &'static str {
        match self {
            Self::Totp => "totp",
            Self::Recovery => "recovery_code",
        }
    }
}

fn seal_context(account_id: Uuid) -> String {
    format!("admin-mfa-secret:{account_id}")
}

impl AdminAuthService {
    /// The challenge after a right password. `None` when the `Account` has no confirmed MFA: the
    /// session then opens only the enrollment (BR26). The caller holds the `Account` lock.
    pub(super) async fn challenge_for(
        &self,
        conn: &mut PgConnection,
        account: &AccountAuth,
    ) -> Result<Option<MfaChallenge>, AdminAuthError> {
        let credential = mfa_repository::find_credential(conn, account.id).await?;
        if !credential.is_some_and(|c| c.confirmed) {
            return Ok(None);
        }
        let now = OffsetDateTime::now_utc();
        let expires_at = now + CHALLENGE_LIFE;
        let claims = MfaChallengeClaims {
            account_id: account.id,
            password_changed_at: account.password_changed_at,
        };
        let token = self.tokens.issue_mfa_challenge(&claims, now, expires_at)?;
        Ok(Some(MfaChallenge { token, expires_at }))
    }

    /// Finishes a sign-in with a TOTP or a recovery code (BR27 to BR30).
    ///
    /// Errors: `RateLimited` and `LimitStoreUnavailable` as in `login`; `ChallengeExpired` for an old
    /// or foreign challenge, a changed password, a suspension, or an MFA reset; `AccountLocked`;
    /// `InvalidLoginCode` for a wrong or used code, which counts toward the lock (BR29).
    pub(in crate::modules::admin::auth) async fn verify_mfa(
        &self,
        input: VerifyMfaInput,
    ) -> Result<LoginOutput, AdminAuthError> {
        self.check_ip_limit(MFA_IP_SCOPE, input.ip).await?;
        let claims = self
            .tokens
            .verify_mfa_challenge(&input.challenge_token)
            .map_err(|_| AdminAuthError::ChallengeExpired)?;

        let mut tx = self.db.begin().await?;
        let account = repository::lock_account_by_id(&mut tx, claims.account_id)
            .await?
            .filter(|now| {
                now.status == AccountStatus::Active
                    && now.password_changed_at == claims.password_changed_at
            })
            .ok_or(AdminAuthError::ChallengeExpired)?;
        if account.locked {
            return Err(locked_error(account.lock_remaining_secs));
        }
        let (credential, secret) = self
            .confirmed_secret(&mut tx, account.id)
            .await?
            .ok_or(AdminAuthError::ChallengeExpired)?;

        let actor = Actor::new(account.id, [], false);
        let Some(proof) = use_code(&mut tx, account.id, &secret, &input.code).await? else {
            return Err(fail_code(tx, &actor, AdminAuthError::InvalidLoginCode).await?);
        };
        if proof == Proof::Recovery {
            record(
                &mut tx,
                &actor,
                "admin_auth.recovery_code_used",
                account.id,
                None,
            )
            .await?;
        }
        if self.sealer.is_outdated(&credential.secret.key_id) {
            let sealed = self.sealer.seal(&seal_context(account.id), &secret)?;
            mfa_repository::replace_sealed_secret(&mut tx, account.id, &sealed).await?;
        }
        repository::record_login(&mut *tx, account.id).await?;
        let session =
            open_session(&mut tx, &actor, input.ip, input.user_agent, proof.name()).await?;
        tx.commit().await?;
        self.output_of(&session)
    }

    /// Makes a new secret for an `Account` without MFA. A second call replaces the first secret.
    ///
    /// Errors: `MfaAlreadyEnrolled`.
    pub(in crate::modules::admin::auth) async fn enroll_mfa(
        &self,
        actor: &Actor,
        email: &str,
    ) -> Result<Enrollment, AdminAuthError> {
        let account_id = actor.user_id();
        let secret = mfa::new_secret()?;
        let otpauth_uri = SecretString::from(mfa::otpauth_uri(&secret, email)?);
        let sealed = self.sealer.seal(&seal_context(account_id), &secret)?;

        let mut tx = self.db.begin().await?;
        lock_own_account(&mut tx, actor).await?;
        if !mfa_repository::start_enrollment(&mut tx, account_id, &sealed).await? {
            return Err(AdminAuthError::MfaAlreadyEnrolled);
        }
        record(
            &mut tx,
            actor,
            "admin_auth.mfa_enroll_start",
            account_id,
            None,
        )
        .await?;
        tx.commit().await?;
        Ok(Enrollment {
            secret,
            otpauth_uri,
        })
    }

    /// Turns MFA on with the first code and returns the recovery codes, once. Every other session
    /// ends: one that a stranger opened with the temporary password must not become a full one.
    ///
    /// Errors: the limit errors of `login`; `MfaNotStarted`; `MfaAlreadyEnrolled`; `AccountLocked`; `InvalidCode`, which counts
    /// toward the lock.
    pub(in crate::modules::admin::auth) async fn confirm_mfa(
        &self,
        actor: &Actor,
        session_id: Uuid,
        code: &SecretString,
        ip: Option<IpAddr>,
    ) -> Result<Vec<String>, AdminAuthError> {
        self.check_ip_limit(MFA_IP_SCOPE, ip).await?;
        let account_id = actor.user_id();
        let mut tx = self.db.begin().await?;
        lock_own_account(&mut tx, actor).await?;
        let credential = mfa_repository::find_credential(&mut tx, account_id)
            .await?
            .ok_or(AdminAuthError::MfaNotStarted)?;
        if credential.confirmed {
            return Err(AdminAuthError::MfaAlreadyEnrolled);
        }
        let secret = self
            .sealer
            .open(&seal_context(account_id), &credential.secret)?;
        if use_totp(&mut tx, account_id, &secret, code)
            .await?
            .is_none()
        {
            return Err(fail_code(tx, actor, AdminAuthError::InvalidCode).await?);
        }
        if !mfa_repository::confirm_enrollment(&mut tx, account_id).await? {
            return Err(AdminAuthError::MfaAlreadyEnrolled);
        }
        let texts = store_new_codes(&mut tx, account_id).await?;
        repository::clear_failures(&mut *tx, account_id).await?;
        let revoked = repository::revoke_other_sessions(&mut *tx, account_id, session_id).await?;
        let payload = serde_json::json!({ "revoked_other_sessions": revoked });
        record(
            &mut tx,
            actor,
            "admin_auth.mfa_enroll",
            account_id,
            Some(payload),
        )
        .await?;
        tx.commit().await?;
        Ok(texts)
    }

    /// Replaces every recovery code after a TOTP code (BR30). A recovery code cannot renew itself.
    ///
    /// Errors: the limit errors of `login`; `MfaNotStarted`; `AccountLocked`; `InvalidCode`, which counts toward the lock.
    pub(in crate::modules::admin::auth) async fn renew_recovery_codes(
        &self,
        actor: &Actor,
        code: &SecretString,
        ip: Option<IpAddr>,
    ) -> Result<Vec<String>, AdminAuthError> {
        self.check_ip_limit(MFA_IP_SCOPE, ip).await?;
        let account_id = actor.user_id();
        let mut tx = self.db.begin().await?;
        lock_own_account(&mut tx, actor).await?;
        let (_, secret) = self
            .confirmed_secret(&mut tx, account_id)
            .await?
            .ok_or(AdminAuthError::MfaNotStarted)?;
        if use_totp(&mut tx, account_id, &secret, code)
            .await?
            .is_none()
        {
            return Err(fail_code(tx, actor, AdminAuthError::InvalidCode).await?);
        }
        let texts = store_new_codes(&mut tx, account_id).await?;
        repository::clear_failures(&mut *tx, account_id).await?;
        record(
            &mut tx,
            actor,
            "admin_auth.recovery_codes_renew",
            account_id,
            None,
        )
        .await?;
        tx.commit().await?;
        Ok(texts)
    }

    /// Removes the MFA of an `Account` inside the caller's transaction, for admin-accounts (BR31,
    /// A02). The caller holds the `Account` lock, ends the sessions, and audits. `false` when there
    /// was none.
    pub(crate) async fn remove_mfa(
        conn: &mut PgConnection,
        account_id: Uuid,
    ) -> sqlx::Result<bool> {
        mfa_repository::delete_credential(conn, account_id).await
    }

    /// Stores a confirmed secret for a seeded UAT `Account` (BR19).
    pub(in crate::modules::admin::auth) async fn seed_confirmed_mfa(
        conn: &mut PgConnection,
        sealer: &platform::auth::SecretSealer,
        account_id: Uuid,
        secret: &SecretString,
    ) -> Result<(), AdminAuthError> {
        let sealed = sealer.seal(&seal_context(account_id), secret)?;
        mfa_repository::start_enrollment(conn, account_id, &sealed).await?;
        mfa_repository::confirm_enrollment(conn, account_id).await?;
        Ok(())
    }

    async fn confirmed_secret(
        &self,
        conn: &mut PgConnection,
        account_id: Uuid,
    ) -> Result<Option<(MfaCredential, SecretString)>, AdminAuthError> {
        let found = mfa_repository::find_credential(conn, account_id).await?;
        let Some(credential) = found.filter(|credential| credential.confirmed) else {
            return Ok(None);
        };
        let secret = self
            .sealer
            .open(&seal_context(account_id), &credential.secret)?;
        Ok(Some((credential, secret)))
    }
}

/// Locks the row of the caller. A suspended `Account` is 401 (BR10), a locked one waits (BR15).
async fn lock_own_account(conn: &mut PgConnection, actor: &Actor) -> Result<(), AdminAuthError> {
    let account = repository::lock_account_by_id(conn, actor.user_id())
        .await?
        .filter(|account| account.status == AccountStatus::Active)
        .ok_or(AdminAuthError::AccountNotFound)?;
    if account.locked {
        return Err(locked_error(account.lock_remaining_secs));
    }
    Ok(())
}

/// Checks a TOTP code and uses its step. `None` for a wrong, malformed, or used code.
async fn use_totp(
    conn: &mut PgConnection,
    account_id: Uuid,
    secret: &SecretString,
    code: &SecretString,
) -> Result<Option<Proof>, AdminAuthError> {
    let Some(TypedCode::Totp(code)) = mfa::parse_code(code.expose_secret()) else {
        return Ok(None);
    };
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let Some(step) = mfa::matching_step(secret, &code, now)? else {
        return Ok(None);
    };
    let fresh = mfa_repository::use_step(conn, account_id, step).await?;
    Ok(fresh.then_some(Proof::Totp))
}

/// Checks a TOTP or a recovery code and uses it.
async fn use_code(
    conn: &mut PgConnection,
    account_id: Uuid,
    secret: &SecretString,
    code: &SecretString,
) -> Result<Option<Proof>, AdminAuthError> {
    if let Some(TypedCode::Recovery(hash)) = mfa::parse_code(code.expose_secret()) {
        let used = mfa_repository::use_recovery_code(conn, account_id, &hash).await?;
        return Ok(used.then_some(Proof::Recovery));
    }
    use_totp(conn, account_id, secret, code).await
}

/// Counts a wrong code like a wrong password, commits the count, and returns the answer (BR29).
async fn fail_code(
    mut tx: Transaction<'_, Postgres>,
    actor: &Actor,
    wrong: AdminAuthError,
) -> Result<AdminAuthError, AdminAuthError> {
    let failure = record_failure(&mut tx, actor, "admin_auth.mfa_failed").await?;
    tx.commit().await?;
    Ok(if failure.locked_now {
        locked_error(failure.lock_remaining_secs)
    } else {
        wrong
    })
}

async fn store_new_codes(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> Result<Vec<String>, AdminAuthError> {
    let (texts, hashes): (Vec<String>, Vec<Vec<u8>>) = mfa::new_recovery_codes()?
        .into_iter()
        .map(|code| (code.text, code.hash))
        .unzip();
    mfa_repository::replace_recovery_codes(conn, account_id, &hashes).await?;
    Ok(texts)
}
