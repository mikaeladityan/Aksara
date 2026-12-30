//! SQL of the second factor. The caller holds the `Account` row lock, so two requests of one
//! `Account` never run these statements at the same time.

use platform::auth::Sealed;
use sqlx::PgConnection;
use uuid::Uuid;

/// A stored credential. `confirmed` is false while the enrollment waits for its first code.
#[derive(Debug, Clone)]
pub(in crate::modules::admin::auth) struct MfaCredential {
    pub secret: Sealed,
    pub confirmed: bool,
}

pub(in crate::modules::admin::auth) async fn find_credential(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<Option<MfaCredential>> {
    let row = sqlx::query!(
        r#"SELECT key_id, secret_encrypted, (confirmed_at IS NOT NULL) AS "confirmed!"
             FROM admin_mfa_credentials WHERE account_id = $1"#,
        account_id,
    )
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|row| MfaCredential {
        secret: Sealed {
            key_id: row.key_id,
            value: row.secret_encrypted,
        },
        confirmed: row.confirmed,
    }))
}

/// Starts an enrollment, or replaces one that was never confirmed. `false` when the `Account` is
/// enrolled: a confirmed secret is never replaced here.
pub(in crate::modules::admin::auth) async fn start_enrollment(
    conn: &mut PgConnection,
    account_id: Uuid,
    secret: &Sealed,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "INSERT INTO admin_mfa_credentials (account_id, secret_encrypted, key_id) VALUES ($1, $2, $3)
         ON CONFLICT (account_id) DO UPDATE
            SET secret_encrypted = EXCLUDED.secret_encrypted, key_id = EXCLUDED.key_id,
                last_used_step = 0, created_at = now()
          WHERE admin_mfa_credentials.confirmed_at IS NULL",
        account_id,
        secret.value,
        secret.key_id,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub(in crate::modules::admin::auth) async fn confirm_enrollment(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_mfa_credentials SET confirmed_at = now()
          WHERE account_id = $1 AND confirmed_at IS NULL",
        account_id,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Stores the same secret under another key (BR33).
pub(in crate::modules::admin::auth) async fn replace_sealed_secret(
    conn: &mut PgConnection,
    account_id: Uuid,
    secret: &Sealed,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_mfa_credentials SET secret_encrypted = $2, key_id = $3 WHERE account_id = $1",
        account_id,
        secret.value,
        secret.key_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Accepts the code of one 30 s step once (BR28). `false` when this step or a later one was used.
pub(in crate::modules::admin::auth) async fn use_step(
    conn: &mut PgConnection,
    account_id: Uuid,
    step: i64,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_mfa_credentials SET last_used_step = $2
          WHERE account_id = $1 AND last_used_step < $2",
        account_id,
        step,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Uses one recovery code. `false` when it is unknown or was used before.
pub(in crate::modules::admin::auth) async fn use_recovery_code(
    conn: &mut PgConnection,
    account_id: Uuid,
    code_hash: &[u8],
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_mfa_recovery_codes SET used_at = now()
          WHERE account_id = $1 AND code_hash = $2 AND used_at IS NULL",
        account_id,
        code_hash,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Replaces every recovery code, used or not, with new ones (BR30).
pub(in crate::modules::admin::auth) async fn replace_recovery_codes(
    conn: &mut PgConnection,
    account_id: Uuid,
    code_hashes: &[Vec<u8>],
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM admin_mfa_recovery_codes WHERE account_id = $1",
        account_id,
    )
    .execute(&mut *conn)
    .await?;
    let ids: Vec<Uuid> = code_hashes.iter().map(|_| Uuid::now_v7()).collect();
    sqlx::query!(
        "INSERT INTO admin_mfa_recovery_codes (id, account_id, code_hash)
         SELECT id, $2, code_hash FROM UNNEST($1::uuid[], $3::bytea[]) AS code (id, code_hash)",
        &ids,
        account_id,
        code_hashes,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes the credential; the foreign key removes the recovery codes. `false` when there was none.
pub(in crate::modules::admin::auth) async fn delete_credential(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "DELETE FROM admin_mfa_credentials WHERE account_id = $1",
        account_id,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}
