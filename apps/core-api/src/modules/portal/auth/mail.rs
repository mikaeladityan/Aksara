//! The four mails of this module: their Indonesian texts, and the send that happens at most once
//! (J03). No mail holds text that a visitor typed (BR26), and every link starts with the configured
//! Portal address (AB10).

use std::{sync::Arc, time::Duration};

use platform::{
    auth::TokenCodec,
    mail::{Mail, MailError, Mailer},
    outbox,
};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use super::repository;

/// Why a mail job failed. No variant carries an address, a text, or a token (S03).
#[derive(Debug, thiserror::Error)]
pub(crate) enum MailJobError {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("the mail link could not be made")]
    Link,
    #[error("the mail server refused the mail")]
    Refused,
    #[error("the mail can never be sent")]
    Invalid,
}

/// Sends the mails. A job whose row is gone does nothing.
#[derive(Clone)]
pub(crate) struct PortalMailService {
    db: PgPool,
    tokens: TokenCodec,
    mailer: Arc<dyn Mailer>,
    origin: Arc<str>,
}

impl PortalMailService {
    pub(crate) fn new(
        db: PgPool,
        tokens: TokenCodec,
        mailer: Arc<dyn Mailer>,
        origin: &str,
    ) -> Self {
        Self {
            db,
            tokens,
            mailer,
            origin: origin.into(),
        }
    }

    /// The link that confirms an open registration (BR3). Nothing when the link is used, replaced,
    /// or ended (BR4).
    pub(super) async fn send_confirmation(
        &self,
        registration_id: Uuid,
        mail_id: Uuid,
    ) -> Result<(), MailJobError> {
        let Some(row) = repository::find_registration_mail(&self.db, registration_id).await? else {
            return Ok(());
        };
        let token = self
            .tokens
            .issue_registration_link(registration_id, row.requested_at, row.expires_at)
            .map_err(|_| MailJobError::Link)?;
        let link = format!("{}/register/confirm?token={token}", self.origin);
        self.post(mail_id, confirmation_text(row.email, &link))
            .await
    }

    /// The notice that a registration named an email with an account (BR5).
    pub(super) async fn send_account_exists(
        &self,
        account_id: Uuid,
        mail_id: Uuid,
    ) -> Result<(), MailJobError> {
        let Some(email) = repository::find_account_email(&self.db, account_id).await? else {
            return Ok(());
        };
        self.post(mail_id, account_exists_text(email, &self.origin))
            .await
    }

    /// The reset link (BR12). Nothing when the link is used, replaced, or ended.
    pub(super) async fn send_reset(
        &self,
        reset_id: Uuid,
        mail_id: Uuid,
    ) -> Result<(), MailJobError> {
        let Some(row) = repository::find_reset_mail(&self.db, reset_id).await? else {
            return Ok(());
        };
        let token = self
            .tokens
            .issue_reset_link(reset_id, row.requested_at, row.expires_at)
            .map_err(|_| MailJobError::Link)?;
        let link = format!("{}/reset-password?token={token}", self.origin);
        self.post(mail_id, reset_text(row.email, &link)).await
    }

    /// The notice after a finished reset (BR14).
    pub(super) async fn send_password_changed(
        &self,
        account_id: Uuid,
        mail_id: Uuid,
    ) -> Result<(), MailJobError> {
        let Some(email) = repository::find_account_email(&self.db, account_id).await? else {
            return Ok(());
        };
        self.post(mail_id, password_changed_text(email, &self.origin))
            .await
    }

    /// The configured Portal address. Every link of a mail starts with it (AB10).
    pub(crate) fn origin(&self) -> &str {
        &self.origin
    }

    /// The email of an account, for a mail of another Portal module.
    pub(crate) async fn account_email(&self, account_id: Uuid) -> sqlx::Result<Option<String>> {
        repository::find_account_email(&self.db, account_id).await
    }

    /// Puts a refused mail back in the outbox, to be sent after `pause`.
    pub(crate) async fn send_later<J: Serialize>(
        &self,
        queue: &str,
        job: &J,
        pause: Duration,
    ) -> sqlx::Result<()> {
        outbox::enqueue_after(&self.db, queue, job, pause).await
    }

    /// Claims the mail id, then sends (J03). Only a clear refusal gives the claim back, so the
    /// retry sends. A crash or an unknown outcome keeps it: a lost mail is better than
    /// a double one, because the person can ask again (ADR 0021).
    pub(crate) async fn post(&self, mail_id: Uuid, mail: Mail) -> Result<(), MailJobError> {
        if !repository::claim_mail(&self.db, mail_id).await? {
            return Ok(());
        }
        match self.mailer.send(&mail).await {
            Ok(()) => Ok(()),
            Err(MailError::Unclear) => {
                tracing::warn!(%mail_id, "the outcome of a mail is unknown; it is not sent again");
                Ok(())
            }
            Err(MailError::Refused) => {
                repository::release_mail(&self.db, mail_id).await?;
                Err(MailJobError::Refused)
            }
            Err(MailError::Invalid) => Err(MailJobError::Invalid),
        }
    }
}

fn confirmation_text(to: String, link: &str) -> Mail {
    Mail {
        to,
        subject: "Konfirmasi akun Aksara".to_owned(),
        body: format!(
            "Halo,\n\n\
             Buka tautan ini untuk membuat password dan mengaktifkan akun Aksara:\n{link}\n\n\
             Tautan berlaku 24 jam.\n\
             Jika Anda tidak mendaftar, abaikan email ini.\n"
        ),
    }
}

fn account_exists_text(to: String, origin: &str) -> Mail {
    Mail {
        to,
        subject: "Akun Aksara Anda sudah ada".to_owned(),
        body: format!(
            "Halo,\n\n\
             Ada permintaan daftar dengan email ini. Akunnya sudah ada.\n\n\
             Masuk:\n{origin}/login\n\n\
             Lupa password:\n{origin}/forgot-password\n\n\
             Jika Anda tidak memintanya, abaikan email ini.\n"
        ),
    }
}

fn reset_text(to: String, link: &str) -> Mail {
    Mail {
        to,
        subject: "Buat password baru Aksara".to_owned(),
        body: format!(
            "Halo,\n\n\
             Buka tautan ini untuk membuat password baru:\n{link}\n\n\
             Tautan berlaku 30 menit.\n\
             Jika Anda tidak memintanya, abaikan email ini. Password Anda tetap.\n"
        ),
    }
}

fn password_changed_text(to: String, origin: &str) -> Mail {
    Mail {
        to,
        subject: "Password Aksara Anda sudah diganti".to_owned(),
        body: format!(
            "Halo,\n\n\
             Password akun Aksara Anda sudah diganti. Semua sesi sudah keluar.\n\n\
             Jika bukan Anda yang menggantinya, buat password baru di sini:\n\
             {origin}/forgot-password\n"
        ),
    }
}
