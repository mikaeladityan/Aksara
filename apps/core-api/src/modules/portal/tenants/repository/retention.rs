//! SQL of the mail jobs and of the daily cleanup (A05). A function of one Lembaga runs inside
//! `begin_tenant`. Times compared after a lock wait come from `clock_timestamp()` (L008).

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

/// The address of an invitation that may still be mailed: open, in time, and its Lembaga open.
pub(in crate::modules::portal::tenants) async fn find_invitation_mail(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    id: Uuid,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar!(
        "SELECT i.email FROM portal_invitations i
           JOIN tenants t ON t.id = i.tenant_id
          WHERE i.tenant_id = $1 AND i.id = $2 AND i.status = 'open'
            AND i.expires_at > clock_timestamp() AND t.closed_at IS NULL",
        tenant_id,
        id,
    )
    .fetch_optional(db)
    .await
}

/// The next Lembaga by id, open or closed.
pub(in crate::modules::portal::tenants) async fn tenants_after(
    db: impl PgExecutor<'_>,
    after: Uuid,
    limit: i64,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM tenants WHERE id > $1 ORDER BY id LIMIT $2",
        after,
        limit,
    )
    .fetch_all(db)
    .await
}

/// The next Lembaga by id that was closed for more than 30 days (BR21).
pub(in crate::modules::portal::tenants) async fn closed_past_limit(
    db: impl PgExecutor<'_>,
    after: Uuid,
    limit: i64,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM tenants
          WHERE closed_at < clock_timestamp() - interval '30 days' AND id > $1
          ORDER BY id LIMIT $2",
        after,
        limit,
    )
    .fetch_all(db)
    .await
}

/// The same limit again, to run after the lock of the Lembaga. `false` when it is gone or was reopened.
pub(in crate::modules::portal::tenants) async fn is_past_limit(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<bool> {
    let past = sqlx::query_scalar!(
        r#"SELECT COALESCE(closed_at < clock_timestamp() - interval '30 days', FALSE) AS "past!"
             FROM tenants WHERE id = $1"#,
        tenant_id,
    )
    .fetch_optional(db)
    .await?;
    Ok(past == Some(true))
}

/// Ends at most `limit` open invitations that are past their time (BR12).
pub(in crate::modules::portal::tenants) async fn expire_invitations(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    limit: i64,
) -> sqlx::Result<u64> {
    let done = sqlx::query!(
        "UPDATE portal_invitations
            SET status = 'expired', ended_at = clock_timestamp(), updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND id IN (
                SELECT id FROM portal_invitations
                 WHERE tenant_id = $1 AND status = 'open' AND expires_at <= clock_timestamp()
                 LIMIT $2)",
        tenant_id,
        limit,
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected())
}

/// Deletes at most `limit` invitations that ended more than 7 days ago (D11).
pub(in crate::modules::portal::tenants) async fn delete_ended_invitations(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    limit: i64,
) -> sqlx::Result<u64> {
    let done = sqlx::query!(
        "DELETE FROM portal_invitations
          WHERE tenant_id = $1 AND id IN (
                SELECT id FROM portal_invitations
                 WHERE tenant_id = $1 AND ended_at < clock_timestamp() - interval '7 days'
                 LIMIT $2)",
        tenant_id,
        limit,
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected())
}

/// Deletes at most `limit` sends of more than 2 days ago (D11).
pub(in crate::modules::portal::tenants) async fn delete_old_sends(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    limit: i64,
) -> sqlx::Result<u64> {
    let done = sqlx::query!(
        "DELETE FROM portal_invitation_sends
          WHERE tenant_id = $1 AND id IN (
                SELECT id FROM portal_invitation_sends
                 WHERE tenant_id = $1 AND sent_at < clock_timestamp() - interval '2 days'
                 LIMIT $2)",
        tenant_id,
        limit,
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected())
}

/// Deletes the Lembaga and every row of it (BR21). Returns the count. Each foreign key is RESTRICT, so
/// a forgotten table stops the deletion.
pub(in crate::modules::portal::tenants) async fn delete_tenant(
    conn: &mut PgConnection,
    tenant_id: Uuid,
) -> sqlx::Result<u64> {
    let sends = sqlx::query!(
        "DELETE FROM portal_invitation_sends WHERE tenant_id = $1",
        tenant_id,
    )
    .execute(&mut *conn)
    .await?;
    let invitations = sqlx::query!(
        "DELETE FROM portal_invitations WHERE tenant_id = $1",
        tenant_id,
    )
    .execute(&mut *conn)
    .await?;
    let members = sqlx::query!("DELETE FROM portal_members WHERE tenant_id = $1", tenant_id)
        .execute(&mut *conn)
        .await?;
    let tenant = sqlx::query!("DELETE FROM tenants WHERE id = $1", tenant_id)
        .execute(&mut *conn)
        .await?;
    Ok([sends, invitations, members, tenant]
        .iter()
        .map(sqlx::postgres::PgQueryResult::rows_affected)
        .sum())
}
