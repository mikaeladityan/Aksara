//! SQL of the registration and reset links and of the mail slot (A05). Every time comparison uses
//! the database clock. Lock order: mail slot, account, then identity, reset, and sessions.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use super::super::model::{OpenRegistration, OpenReset};

/// Takes the slot of one mail for this address (BR21, BR27). One conditional upsert: it changes the
/// row only 60 seconds after the last mail and below 3 mails in the hour. `false` means: write
/// nothing else and send nothing (D12).
pub(in crate::modules::portal::auth) async fn take_mail_slot(
    conn: &mut PgConnection,
    kind: &str,
    email_hash: &[u8],
) -> sqlx::Result<bool> {
    let taken = sqlx::query!(
        r#"
        INSERT INTO portal_mail_requests AS slot (kind, email_hash, sent_count)
        VALUES ($1, $2, 1)
        ON CONFLICT (kind, email_hash) DO UPDATE
           SET last_sent_at = now(),
               window_started_at = CASE WHEN slot.window_started_at <= now() - interval '1 hour'
                                        THEN now() ELSE slot.window_started_at END,
               sent_count = CASE WHEN slot.window_started_at <= now() - interval '1 hour'
                                 THEN 1 ELSE slot.sent_count + 1 END
         WHERE slot.last_sent_at <= now() - interval '60 seconds'
           AND (slot.window_started_at <= now() - interval '1 hour' OR slot.sent_count < 3)
        "#,
        kind,
        email_hash,
    )
    .execute(conn)
    .await?;
    Ok(taken.rows_affected() == 1)
}

/// Stores the open registration of this email. A new id replaces the older one, so the older link
/// is dead (BR4). The link lives 24 hours (BR3).
pub(in crate::modules::portal::auth) async fn upsert_registration(
    conn: &mut PgConnection,
    id: Uuid,
    email: &str,
    name: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO portal_registrations (id, email, name, expires_at)
        VALUES ($1, $2, $3, now() + interval '24 hours')
        ON CONFLICT (email) DO UPDATE
           SET id = EXCLUDED.id, name = EXCLUDED.name,
               requested_at = now(), expires_at = EXCLUDED.expires_at
        "#,
        id,
        email,
        name,
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::modules::portal::auth) async fn find_registration(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<OpenRegistration>> {
    sqlx::query_as!(
        OpenRegistration,
        "SELECT name, email FROM portal_registrations WHERE id = $1 AND expires_at > now()",
        id,
    )
    .fetch_optional(db)
    .await
}

/// Uses the link: removes the row while it is alive. Two parallel calls give one row (D12).
pub(in crate::modules::portal::auth) async fn take_registration(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<OpenRegistration>> {
    sqlx::query_as!(
        OpenRegistration,
        "DELETE FROM portal_registrations WHERE id = $1 AND expires_at > now()
         RETURNING name, email",
        id,
    )
    .fetch_optional(conn)
    .await
}

/// Inserts an account. `false` when the email has one already (BR1). `password_hash` is `None` for
/// an account that comes from Google.
pub(in crate::modules::portal::auth) async fn insert_account(
    conn: &mut PgConnection,
    id: Uuid,
    email: &str,
    name: &str,
    password_hash: Option<&str>,
) -> sqlx::Result<bool> {
    let inserted = sqlx::query!(
        r#"
        INSERT INTO portal_accounts (id, email, name, password_hash, password_changed_at)
        VALUES ($1, $2, $3, $4, CASE WHEN $4::text IS NULL THEN NULL ELSE now() END)
        ON CONFLICT (email) DO NOTHING
        "#,
        id,
        email,
        name,
        password_hash,
    )
    .execute(conn)
    .await?;
    Ok(inserted.rows_affected() == 1)
}

/// Stores the one open reset of the account. A new id replaces the older one (BR12). The link lives
/// 30 minutes.
pub(in crate::modules::portal::auth) async fn upsert_password_reset(
    conn: &mut PgConnection,
    account_id: Uuid,
    id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"
        INSERT INTO portal_password_resets (account_id, id, expires_at)
        VALUES ($1, $2, now() + interval '30 minutes')
        ON CONFLICT (account_id) DO UPDATE
           SET id = EXCLUDED.id, requested_at = now(), expires_at = EXCLUDED.expires_at
        "#,
        account_id,
        id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::modules::portal::auth) async fn find_password_reset(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<OpenReset>> {
    sqlx::query_as!(
        OpenReset,
        "SELECT a.id AS account_id, a.email, a.name
           FROM portal_password_resets r
           JOIN portal_accounts a ON a.id = r.account_id
          WHERE r.id = $1 AND r.expires_at > now()",
        id,
    )
    .fetch_optional(db)
    .await
}

/// Uses the link: removes the row while it is alive. `false` when it is used, replaced, or ended.
pub(in crate::modules::portal::auth) async fn take_password_reset(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<bool> {
    let taken = sqlx::query!(
        "DELETE FROM portal_password_resets WHERE id = $1 AND expires_at > now()",
        id,
    )
    .execute(conn)
    .await?;
    Ok(taken.rows_affected() == 1)
}

/// Removes the open reset of the account, so a link sent for an older password is dead.
pub(in crate::modules::portal::auth) async fn delete_password_reset_of(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM portal_password_resets WHERE account_id = $1",
        account_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Ends every live session of the account (BR14). Returns the count. The stamp uses
/// `clock_timestamp()`: a sign-in that committed while this transaction waited for the account is
/// newer than `now()` (D07).
pub(in crate::modules::portal::auth) async fn revoke_all_sessions(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "UPDATE portal_sessions SET revoked_at = clock_timestamp()
          WHERE account_id = $1 AND revoked_at IS NULL",
        account_id,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}
