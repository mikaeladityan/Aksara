//! SQL of the mail jobs (A05). Every time comparison uses the database clock.

use sqlx::PgExecutor;
use uuid::Uuid;

use super::super::model::LinkMail;

/// The open registration behind a confirmation mail, while its link lives.
pub(in crate::modules::portal::auth) async fn find_registration_mail(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<LinkMail>> {
    sqlx::query_as!(
        LinkMail,
        "SELECT email, requested_at, expires_at FROM portal_registrations
          WHERE id = $1 AND expires_at > now()",
        id,
    )
    .fetch_optional(db)
    .await
}

/// The open reset behind a reset mail, while its link lives.
pub(in crate::modules::portal::auth) async fn find_reset_mail(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<LinkMail>> {
    sqlx::query_as!(
        LinkMail,
        "SELECT a.email, r.requested_at, r.expires_at
           FROM portal_password_resets r
           JOIN portal_accounts a ON a.id = r.account_id
          WHERE r.id = $1 AND r.expires_at > now()",
        id,
    )
    .fetch_optional(db)
    .await
}

pub(in crate::modules::portal::auth) async fn find_account_email(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar!(
        "SELECT email FROM portal_accounts WHERE id = $1",
        account_id,
    )
    .fetch_optional(db)
    .await
}

/// Claims the mail id before the send (J03). `false` when another run has it: send nothing. One
/// statement, so it is its own short transaction.
pub(in crate::modules::portal::auth) async fn claim_mail(
    db: impl PgExecutor<'_>,
    mail_id: Uuid,
) -> sqlx::Result<bool> {
    let claimed = sqlx::query!(
        "INSERT INTO mail_deliveries (mail_id) VALUES ($1) ON CONFLICT (mail_id) DO NOTHING",
        mail_id,
    )
    .execute(db)
    .await?;
    Ok(claimed.rows_affected() == 1)
}

/// Gives the claim back after a clear refusal.
pub(in crate::modules::portal::auth) async fn release_mail(
    db: impl PgExecutor<'_>,
    mail_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM mail_deliveries WHERE mail_id = $1", mail_id)
        .execute(db)
        .await?;
    Ok(())
}
