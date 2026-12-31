//! The two mails of this module: their Indonesian texts. Both are neutral: no name of a Lembaga, of an
//! inviter, or of a recipient, only addresses under the configured Portal origin (BR10). The send
//! itself, at most once, is the one of portal/auth (J03).

use platform::{db, mail::Mail};
use sqlx::PgPool;
use uuid::Uuid;

use super::repository;
use crate::modules::portal::auth::{MailJobError, PortalMailService};

/// Sends the mails. A job whose row is gone or ended does nothing.
#[derive(Clone)]
pub(crate) struct TenantMailService {
    db: PgPool,
    mail: PortalMailService,
}

impl TenantMailService {
    pub(crate) fn new(db: PgPool, mail: PortalMailService) -> Self {
        Self { db, mail }
    }

    /// The mail service of portal/auth, for the retries of a refused mail.
    pub(super) fn portal(&self) -> &PortalMailService {
        &self.mail
    }

    /// The notice of an invitation. Nothing when it is not open, is past its time, or the Lembaga is
    /// closed.
    pub(super) async fn send_invitation(
        &self,
        tenant_id: Uuid,
        invitation_id: Uuid,
        mail_id: Uuid,
    ) -> Result<(), MailJobError> {
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        let email = repository::find_invitation_mail(&mut *tx, tenant_id, invitation_id).await?;
        tx.commit().await?;
        let Some(email) = email else {
            return Ok(());
        };
        let mail = invitation_text(email, self.mail.origin(), invitation_id);
        self.mail.post(mail_id, mail).await
    }

    /// The notice to one Pemilik that a Lembaga of theirs was closed (BR20).
    pub(super) async fn send_closed(
        &self,
        account_id: Uuid,
        mail_id: Uuid,
    ) -> Result<(), MailJobError> {
        let Some(email) = self.mail.account_email(account_id).await? else {
            return Ok(());
        };
        let mail = closed_text(email, self.mail.origin());
        self.mail.post(mail_id, mail).await
    }
}

fn invitation_text(to: String, origin: &str, invitation_id: Uuid) -> Mail {
    Mail {
        to,
        subject: "Anda diundang ke sebuah Lembaga di Aksara".to_owned(),
        body: format!(
            "Halo,\n\n\
             Anda punya undangan ke sebuah Lembaga di Aksara.\n\
             Untuk melihat siapa yang mengundang, buka undangan ini dan masuk dengan email ini:\n\
             {origin}/invitations/{invitation_id}\n\n\
             Belum punya akun? Daftar dengan email ini:\n{origin}/register\n\
             Setelah mendaftar, undangan ada di halaman beranda.\n\n\
             Undangan berakhir dalam 7 hari.\n\
             Jika Anda tidak menunggu undangan ini, abaikan email ini.\n"
        ),
    }
}

fn closed_text(to: String, origin: &str) -> Mail {
    Mail {
        to,
        subject: "Lembaga Anda di Aksara ditutup".to_owned(),
        body: format!(
            "Halo,\n\n\
             Salah satu Lembaga Anda di Aksara ditutup.\n\
             Pemilik dapat membukanya lagi selama 30 hari dari halaman beranda.\n\
             Untuk melihat Lembaga mana, masuk:\n{origin}/login\n"
        ),
    }
}
