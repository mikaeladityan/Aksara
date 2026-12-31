//! Registration and password reset by mail link (BR2 to BR5, BR11 to BR15, BR21, BR27). The API
//! stores the row and the outbox job; the worker seals the row id and sends the mail.

use std::{future::Future, net::IpAddr};

use secrecy::SecretString;
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use tokio::time::{Instant, sleep_until};
use uuid::Uuid;

use super::{MAIL_IP_LIMIT, MAIL_IP_SCOPE, MAIL_IP_WINDOW, PortalActor, PortalAuthService, record};
use crate::modules::portal::auth::{
    error::PortalAuthError,
    jobs::{
        ACCOUNT_EXISTS_MAIL_QUEUE, AccountExistsMailJob, CONFIRMATION_MAIL_QUEUE,
        ConfirmationMailJob, PASSWORD_CHANGED_MAIL_QUEUE, PasswordChangedMailJob, RESET_MAIL_QUEUE,
        ResetMailJob,
    },
    model::{OpenRegistration, OpenReset},
    repository,
};
use platform::{
    auth::{PasswordError, password},
    error::AppError,
    outbox,
};

/// The kind of a mail slot (data.md).
#[derive(Debug, Clone, Copy)]
enum MailKind {
    Registration,
    PasswordReset,
    Invitation,
}

impl MailKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Registration => "registration",
            Self::PasswordReset => "password_reset",
            Self::Invitation => "invitation",
        }
    }
}

pub(in crate::modules::portal::auth) struct StartRegistrationInput {
    pub name: String,
    pub email: String,
    pub ip: Option<IpAddr>,
}

pub(in crate::modules::portal::auth) struct ConfirmRegistrationInput {
    pub token: String,
    pub name: String,
    pub password: SecretString,
    pub ip: Option<IpAddr>,
}

pub(in crate::modules::portal::auth) struct ResetPasswordInput {
    pub token: String,
    pub password: SecretString,
    pub ip: Option<IpAddr>,
}

impl PortalAuthService {
    /// Starts a registration. The caller learns nothing about the account or the mail limit (BR5,
    /// BR21).
    ///
    /// Errors: `RateLimited` over the limit of the client address; `LimitStoreUnavailable`.
    pub(in crate::modules::portal::auth) async fn start_registration(
        &self,
        input: StartRegistrationInput,
    ) -> Result<(), PortalAuthError> {
        self.after_minimum_time(async {
            self.check_mail_limit(input.ip).await?;
            let email = normalized(&input.email);
            let mut tx = self.db.begin().await?;
            if !take_slot(&mut tx, MailKind::Registration, &email).await? {
                return Ok(());
            }
            let mail_id = Uuid::now_v7();
            if let Some(account) = repository::find_account_by_email(&mut *tx, &email).await? {
                let job = AccountExistsMailJob {
                    account_id: account.id,
                    mail_id,
                    tries: 0,
                };
                outbox::enqueue(&mut *tx, ACCOUNT_EXISTS_MAIL_QUEUE, &job).await?;
            } else {
                let registration_id = Uuid::now_v7();
                repository::upsert_registration(&mut tx, registration_id, &email, &input.name)
                    .await?;
                let job = ConfirmationMailJob {
                    registration_id,
                    mail_id,
                    tries: 0,
                };
                outbox::enqueue(&mut *tx, CONFIRMATION_MAIL_QUEUE, &job).await?;
            }
            tx.commit().await?;
            Ok(())
        })
        .await
    }

    /// The name and email behind a confirmation link. Changes nothing (BR13).
    ///
    /// Errors: `LinkInvalid`; the limit errors.
    pub(in crate::modules::portal::auth) async fn open_registration(
        &self,
        token: &str,
        ip: Option<IpAddr>,
    ) -> Result<OpenRegistration, PortalAuthError> {
        self.check_ip_limit(ip).await?;
        let id = self.registration_link_id(token)?;
        repository::find_registration(&self.db, id)
            .await?
            .ok_or(PortalAuthError::LinkInvalid)
    }

    /// Creates the account with its first password and ends the link (BR3, BR13).
    ///
    /// Errors: `LinkInvalid`, also when the email got an account meanwhile; `LinkPasswordTooCommon`;
    /// the limit errors.
    pub(in crate::modules::portal::auth) async fn confirm_registration(
        &self,
        input: ConfirmRegistrationInput,
    ) -> Result<(), PortalAuthError> {
        self.check_ip_limit(input.ip).await?;
        let id = self.registration_link_id(&input.token)?;
        let open = repository::find_registration(&self.db, id)
            .await?
            .ok_or(PortalAuthError::LinkInvalid)?;
        // The hash is made before the transaction (S22).
        let hash = password::hash_new(input.password, &[&open.email, &input.name])
            .await
            .map_err(link_password_error)?;

        let mut tx = self.db.begin().await?;
        let open = repository::take_registration(&mut tx, id)
            .await?
            .ok_or(PortalAuthError::LinkInvalid)?;
        let account_id = Uuid::now_v7();
        let created =
            repository::insert_account(&mut tx, account_id, &open.email, &input.name, Some(&hash))
                .await?;
        if !created {
            return Err(PortalAuthError::LinkInvalid);
        }
        let actor = PortalActor::new(account_id, [], false);
        let payload = serde_json::json!({ "method": "registration" });
        let action = "portal_auth.account_created";
        record(&mut tx, &actor, action, account_id, Some(payload)).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Asks for a reset link. Only an existing account gets a mail, and the caller cannot tell
    /// (BR11).
    ///
    /// Errors: `RateLimited`; `LimitStoreUnavailable`.
    pub(in crate::modules::portal::auth) async fn start_password_reset(
        &self,
        email: &str,
        ip: Option<IpAddr>,
    ) -> Result<(), PortalAuthError> {
        self.after_minimum_time(async {
            self.check_mail_limit(ip).await?;
            let email = normalized(email);
            let mut tx = self.db.begin().await?;
            if !take_slot(&mut tx, MailKind::PasswordReset, &email).await? {
                return Ok(());
            }
            if let Some(account) = repository::find_account_by_email(&mut *tx, &email).await? {
                let reset_id = Uuid::now_v7();
                repository::upsert_password_reset(&mut tx, account.id, reset_id).await?;
                let actor = PortalActor::new(account.id, [], false);
                let action = "portal_auth.password_reset_requested";
                record(&mut tx, &actor, action, account.id, None).await?;
                let job = ResetMailJob {
                    reset_id,
                    mail_id: Uuid::now_v7(),
                    tries: 0,
                };
                outbox::enqueue(&mut *tx, RESET_MAIL_QUEUE, &job).await?;
            }
            // The slot of an unknown email stays too, so both cases cost the same.
            tx.commit().await?;
            Ok(())
        })
        .await
    }

    /// Checks a reset link. Changes nothing (BR13).
    ///
    /// Errors: `LinkInvalid`; the limit errors.
    pub(in crate::modules::portal::auth) async fn open_password_reset(
        &self,
        token: &str,
        ip: Option<IpAddr>,
    ) -> Result<(), PortalAuthError> {
        self.check_ip_limit(ip).await?;
        self.live_reset(token).await.map(|_| ())
    }

    /// Saves the new password, removes the lock, ends every session, and sends a notice (BR14). It
    /// also gives a Google account its first password (BR15).
    ///
    /// Errors: `LinkInvalid`; `LinkPasswordTooCommon`; the limit errors.
    pub(in crate::modules::portal::auth) async fn reset_password(
        &self,
        input: ResetPasswordInput,
    ) -> Result<(), PortalAuthError> {
        self.check_ip_limit(input.ip).await?;
        let (reset_id, open) = self.live_reset(&input.token).await?;
        let hash = password::hash_new(input.password, &[&open.email, &open.name])
            .await
            .map_err(link_password_error)?;

        let mut tx = self.db.begin().await?;
        // Lock order: the account before its reset.
        repository::lock_account_by_id(&mut tx, open.account_id)
            .await?
            .ok_or(PortalAuthError::LinkInvalid)?;
        if !repository::take_password_reset(&mut tx, reset_id).await? {
            return Err(PortalAuthError::LinkInvalid);
        }
        repository::set_password(&mut *tx, open.account_id, &hash).await?;
        let revoked = repository::revoke_all_sessions(&mut tx, open.account_id).await?;
        let actor = PortalActor::new(open.account_id, [], false);
        let payload = serde_json::json!({ "revoked_sessions": revoked });
        let action = "portal_auth.password_reset";
        record(&mut tx, &actor, action, open.account_id, Some(payload)).await?;
        let job = PasswordChangedMailJob {
            account_id: open.account_id,
            mail_id: Uuid::now_v7(),
            tries: 0,
        };
        outbox::enqueue(&mut *tx, PASSWORD_CHANGED_MAIL_QUEUE, &job).await?;
        tx.commit().await?;
        Ok(())
    }

    fn registration_link_id(&self, token: &str) -> Result<Uuid, PortalAuthError> {
        self.tokens
            .verify_registration_link(token)
            .map_err(|_| PortalAuthError::LinkInvalid)
    }

    async fn live_reset(&self, token: &str) -> Result<(Uuid, OpenReset), PortalAuthError> {
        let id = self
            .tokens
            .verify_reset_link(token)
            .map_err(|_| PortalAuthError::LinkInvalid)?;
        let open = repository::find_password_reset(&self.db, id)
            .await?
            .ok_or(PortalAuthError::LinkInvalid)?;
        Ok((id, open))
    }

    /// The limit per client address of a request that sends a mail, for another module (S15).
    pub(crate) async fn limit_mail_request(&self, ip: Option<IpAddr>) -> Result<(), AppError> {
        Ok(self.check_mail_limit(ip).await?)
    }

    /// The slot of one address (BR21) for an invitation mail. `false`: send nothing (AB13).
    pub(crate) async fn take_invitation_mail_slot(
        &self,
        conn: &mut PgConnection,
        email: &str,
    ) -> sqlx::Result<bool> {
        take_slot(conn, MailKind::Invitation, email).await
    }

    async fn check_mail_limit(&self, ip: Option<IpAddr>) -> Result<(), PortalAuthError> {
        self.count_attempt(MAIL_IP_SCOPE, ip, MAIL_IP_LIMIT, MAIL_IP_WINDOW)
            .await
    }

    /// Answers after the same minimum time whatever happened (AB2).
    async fn after_minimum_time<T>(&self, work: impl Future<Output = T>) -> T {
        let until = Instant::now() + self.min_mail_answer;
        let output = work.await;
        sleep_until(until).await;
        output
    }
}

fn link_password_error(error: PasswordError) -> PortalAuthError {
    match error {
        PasswordError::TooCommon => PortalAuthError::LinkPasswordTooCommon,
        other => other.into(),
    }
}

fn normalized(email: &str) -> String {
    email.trim().to_lowercase()
}

/// The slot holds a hash of the email, not the email (data.md).
async fn take_slot(conn: &mut PgConnection, kind: MailKind, email: &str) -> sqlx::Result<bool> {
    let hash = Sha256::digest(email.as_bytes());
    repository::take_mail_slot(conn, kind.as_str(), &hash).await
}
