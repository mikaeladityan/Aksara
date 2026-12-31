//! SQL of the Portal sign-in tables (A05). Every time comparison uses the database clock.

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

mod google;
mod links;
mod mail;
mod purge;

pub(super) use google::{
    delete_registration_of, find_identity_account, find_identity_subject, insert_identity,
    stamp_login,
};
pub(super) use links::{
    delete_password_reset_of, find_password_reset, find_registration, insert_account,
    revoke_all_sessions, take_mail_slot, take_password_reset, take_registration,
    upsert_password_reset, upsert_registration,
};
pub(super) use mail::{
    claim_mail, find_account_email, find_registration_mail, find_reset_mail, release_mail,
};
pub(super) use purge::purge_expired;

use super::model::{AccountAuth, FailureOutcome, NewSession, SessionContext, SessionRow};

/// The hot query: one statement for the session and its account. A revoked, expired, or idle
/// session returns no row (BR9).
pub(super) async fn load_session_context(
    db: impl PgExecutor<'_>,
    session_id: Uuid,
    idle_secs: i64,
) -> sqlx::Result<Option<SessionContext>> {
    sqlx::query_as!(
        SessionContext,
        r#"
        SELECT s.id AS session_id,
               a.id AS account_id,
               a.name,
               a.email,
               (a.password_hash IS NOT NULL) AS "has_password!",
               EXISTS (SELECT 1 FROM portal_identities i
                        WHERE i.account_id = a.id AND i.provider = 'google') AS "google_linked!",
               s.active_tenant_id,
               (s.last_seen_at < now() - interval '1 minute') AS "needs_touch!"
          FROM portal_sessions s
          JOIN portal_accounts a ON a.id = s.account_id
         WHERE s.id = $1
           AND s.revoked_at IS NULL
           AND s.expires_at > now()
           AND s.last_seen_at > now() - make_interval(secs => $2::bigint::float8)
        "#,
        session_id,
        idle_secs,
    )
    .fetch_optional(db)
    .await
}

/// Moves `last_seen_at` forward at most once a minute. One conditional statement (D12).
pub(super) async fn touch_session(db: impl PgExecutor<'_>, session_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_sessions SET last_seen_at = now()
          WHERE id = $1 AND last_seen_at < now() - interval '1 minute'",
        session_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Reads the account of this email without a lock, for the password verify that runs before the
/// transaction. `email` is already lower case.
pub(super) async fn find_account_by_email(
    db: impl PgExecutor<'_>,
    email: &str,
) -> sqlx::Result<Option<AccountAuth>> {
    sqlx::query_as!(
        AccountAuth,
        r#"
        SELECT id,
               password_hash,
               password_changed_at,
               COALESCE(locked_until > now(), false) AS "locked!",
               COALESCE(GREATEST(CEIL(EXTRACT(EPOCH FROM (locked_until - now())))::bigint, 0), 0)
                   AS "lock_remaining_secs!"
          FROM portal_accounts
         WHERE email = $1
        "#,
        email,
    )
    .fetch_optional(db)
    .await
}

/// Same as `find_account_by_email`, by id, for the password change.
pub(super) async fn find_account_by_id(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
) -> sqlx::Result<Option<AccountAuth>> {
    sqlx::query_as!(
        AccountAuth,
        r#"
        SELECT id,
               password_hash,
               password_changed_at,
               COALESCE(locked_until > now(), false) AS "locked!",
               COALESCE(GREATEST(CEIL(EXTRACT(EPOCH FROM (locked_until - now())))::bigint, 0), 0)
                   AS "lock_remaining_secs!"
          FROM portal_accounts
         WHERE id = $1
        "#,
        account_id,
    )
    .fetch_optional(db)
    .await
}

/// Locks the account row for the rest of the transaction. Lock order: the account first, then its
/// sessions (docs/modules/portal-auth/data.md).
pub(super) async fn lock_account_by_id(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<Option<AccountAuth>> {
    sqlx::query_as!(
        AccountAuth,
        r#"
        SELECT id,
               password_hash,
               password_changed_at,
               COALESCE(locked_until > now(), false) AS "locked!",
               COALESCE(GREATEST(CEIL(EXTRACT(EPOCH FROM (locked_until - now())))::bigint, 0), 0)
                   AS "lock_remaining_secs!"
          FROM portal_accounts
         WHERE id = $1
           FOR UPDATE
        "#,
        account_id,
    )
    .fetch_optional(conn)
    .await
}

/// Counts one wrong password. At `threshold` the account locks for `lock_secs` and the counter
/// restarts at zero (BR8). One conditional statement (D12).
pub(super) async fn register_failure(
    conn: &mut PgConnection,
    account_id: Uuid,
    threshold: i32,
    lock_secs: i64,
) -> sqlx::Result<FailureOutcome> {
    let row = sqlx::query!(
        r#"
        UPDATE portal_accounts
           SET failed_login_count = CASE WHEN failed_login_count + 1 >= $2 THEN 0
                                         ELSE failed_login_count + 1 END,
               locked_until = CASE WHEN failed_login_count + 1 >= $2
                                   THEN now() + make_interval(secs => $3::bigint::float8)
                                   ELSE locked_until END,
               updated_at = now()
         WHERE id = $1
        RETURNING (failed_login_count = 0) AS "locked_now!",
                  COALESCE(GREATEST(CEIL(EXTRACT(EPOCH FROM (locked_until - now())))::bigint, 0), 0)
                      AS "lock_remaining_secs!"
        "#,
        account_id,
        threshold,
        lock_secs,
    )
    .fetch_one(conn)
    .await?;
    Ok(FailureOutcome {
        locked_now: row.locked_now,
        lock_remaining_secs: row.lock_remaining_secs,
    })
}

/// A right password: clears the counter and the lock, and stamps the sign-in time.
pub(super) async fn record_login(db: impl PgExecutor<'_>, account_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_accounts
            SET failed_login_count = 0, locked_until = NULL, last_login_at = now(), updated_at = now()
          WHERE id = $1",
        account_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Replaces a hash whose parameters are weaker than the current ones. Not a password change.
/// `old_hash` is the hash the sign-in verified; a parallel sign-in that already replaced it wins.
pub(super) async fn rehash_password(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    old_hash: &str,
    password_hash: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_accounts SET password_hash = $3, updated_at = now()
          WHERE id = $1 AND password_hash = $2",
        account_id,
        old_hash,
        password_hash,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// A changed password: new hash, change time, counter and lock cleared.
pub(super) async fn set_password(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    password_hash: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_accounts
            SET password_hash = $2, password_changed_at = now(),
                failed_login_count = 0, locked_until = NULL, updated_at = now()
          WHERE id = $1",
        account_id,
        password_hash,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Inserts a session that ends `absolute_secs` from now and returns the stored row, so the token
/// carries the database times.
pub(super) async fn insert_session(
    conn: &mut PgConnection,
    session: &NewSession<'_>,
) -> sqlx::Result<SessionRow> {
    sqlx::query_as!(
        SessionRow,
        r#"
        INSERT INTO portal_sessions (id, account_id, ip, user_agent, expires_at, active_tenant_id)
        VALUES ($1, $2, $3::text::inet, $4, now() + make_interval(secs => $5::bigint::float8),
                (SELECT last_tenant_id FROM portal_accounts WHERE id = $2))
        RETURNING id, host(ip) AS ip, user_agent, created_at, last_seen_at, expires_at
        "#,
        session.id,
        session.account_id,
        session.ip,
        session.user_agent,
        session.absolute_secs,
    )
    .fetch_one(conn)
    .await
}

/// Makes `tenant_id` the Lembaga of the session and of the next sign-in. The account row is written
/// first: a sign-in locks the account before its sessions.
pub(super) async fn set_active_tenant(
    conn: &mut PgConnection,
    account_id: Uuid,
    session_id: Uuid,
    tenant_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_accounts SET last_tenant_id = $2 WHERE id = $1",
        account_id,
        tenant_id,
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "UPDATE portal_sessions SET active_tenant_id = $3 WHERE id = $2 AND account_id = $1",
        account_id,
        session_id,
        tenant_id,
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Removes the pointer of one account to `tenant_id`, in its account row first as `set_active_tenant`.
pub(super) async fn clear_active_tenant(
    conn: &mut PgConnection,
    account_id: Uuid,
    tenant_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_accounts SET last_tenant_id = NULL WHERE id = $1 AND last_tenant_id = $2",
        account_id,
        tenant_id,
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "UPDATE portal_sessions SET active_tenant_id = NULL
          WHERE account_id = $1 AND active_tenant_id = $2",
        account_id,
        tenant_id,
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Removes every pointer to `tenant_id`, in the account rows first as `set_active_tenant`.
pub(super) async fn clear_tenant_pointers(
    conn: &mut PgConnection,
    tenant_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_accounts SET last_tenant_id = NULL WHERE last_tenant_id = $1",
        tenant_id,
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query!(
        "UPDATE portal_sessions SET active_tenant_id = NULL WHERE active_tenant_id = $1",
        tenant_id,
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Revokes the oldest live sessions of the account above `keep` (BR10). Returns their ids.
/// The stamp uses `clock_timestamp()`: `now()` is the start of the caller's transaction, which may be old (D07).
pub(super) async fn revoke_sessions_above(
    conn: &mut PgConnection,
    account_id: Uuid,
    keep: i64,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        r#"
        UPDATE portal_sessions SET revoked_at = clock_timestamp()
         WHERE id IN (SELECT id FROM portal_sessions
                       WHERE account_id = $1 AND revoked_at IS NULL
                         AND expires_at > clock_timestamp()
                       ORDER BY created_at DESC, id DESC
                      OFFSET $2)
        RETURNING id
        "#,
        account_id,
        keep,
    )
    .fetch_all(conn)
    .await
}

/// Revokes one live session of this account. `false` when it is not found, already revoked, or
/// belongs to another account (S05).
pub(super) async fn revoke_session(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    session_id: Uuid,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE portal_sessions SET revoked_at = now()
          WHERE id = $1 AND account_id = $2 AND revoked_at IS NULL",
        session_id,
        account_id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Revokes every live session of the account except `keep_session_id` (BR23). Returns the count.
/// The stamp uses `clock_timestamp()`, as in `revoke_sessions_above` (D07).
pub(super) async fn revoke_other_sessions(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    keep_session_id: Uuid,
) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "UPDATE portal_sessions SET revoked_at = clock_timestamp()
          WHERE account_id = $1 AND id <> $2 AND revoked_at IS NULL",
        account_id,
        keep_session_id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

/// Live sessions of the account, newest first, at most `limit`.
pub(super) async fn list_live_sessions(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    idle_secs: i64,
    limit: i64,
) -> sqlx::Result<Vec<SessionRow>> {
    sqlx::query_as!(
        SessionRow,
        r#"
        SELECT id, host(ip) AS ip, user_agent, created_at, last_seen_at, expires_at
          FROM portal_sessions
         WHERE account_id = $1
           AND revoked_at IS NULL
           AND expires_at > now()
           AND last_seen_at > now() - make_interval(secs => $2::bigint::float8)
         ORDER BY created_at DESC, id DESC
         LIMIT $3
        "#,
        account_id,
        idle_secs,
        limit,
    )
    .fetch_all(db)
    .await
}
