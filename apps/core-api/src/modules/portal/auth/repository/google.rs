//! SQL of the Google identities (A05).

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

/// The account of this `sub` (BR16).
pub(in crate::modules::portal::auth) async fn find_identity_account(
    db: impl PgExecutor<'_>,
    subject: &str,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "SELECT account_id FROM portal_identities WHERE provider = 'google' AND subject = $1",
        subject,
    )
    .fetch_optional(db)
    .await
}

/// The `sub` that the account is linked to, if any (BR25).
pub(in crate::modules::portal::auth) async fn find_identity_subject(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar!(
        "SELECT subject FROM portal_identities WHERE provider = 'google' AND account_id = $1",
        account_id,
    )
    .fetch_optional(db)
    .await
}

/// `false` when the `sub` or the account has an identity already (D13).
pub(in crate::modules::portal::auth) async fn insert_identity(
    conn: &mut PgConnection,
    subject: &str,
    account_id: Uuid,
) -> sqlx::Result<bool> {
    let inserted = sqlx::query!(
        "INSERT INTO portal_identities (provider, subject, account_id)
         VALUES ('google', $1, $2)
         ON CONFLICT DO NOTHING",
        subject,
        account_id,
    )
    .execute(conn)
    .await?;
    Ok(inserted.rows_affected() == 1)
}

/// A Google sign-up ends the open registration of that email (BR17).
pub(in crate::modules::portal::auth) async fn delete_registration_of(
    conn: &mut PgConnection,
    email: &str,
) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM portal_registrations WHERE email = $1", email)
        .execute(conn)
        .await?;
    Ok(())
}

/// Stamps a sign-in without a password. The failure counter and the lock of the password stay.
pub(in crate::modules::portal::auth) async fn stamp_login(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_accounts SET last_login_at = now(), updated_at = now() WHERE id = $1",
        account_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}
