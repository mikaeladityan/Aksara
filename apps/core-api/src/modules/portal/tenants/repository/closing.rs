//! SQL of the close and the reopen (A05). Times written after a lock wait come from
//! `clock_timestamp()` (L008).

use sqlx::PgExecutor;
use uuid::Uuid;

/// The roles of the account in a Lembaga, open or closed.
pub(in crate::modules::portal::tenants) async fn find_own_roles(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    account_id: Uuid,
) -> sqlx::Result<Option<Vec<String>>> {
    sqlx::query_scalar!(
        "SELECT roles FROM portal_members WHERE tenant_id = $1 AND account_id = $2",
        tenant_id,
        account_id,
    )
    .fetch_optional(db)
    .await
}

pub(in crate::modules::portal::tenants) async fn close_tenant(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tenants SET closed_at = clock_timestamp(), updated_at = clock_timestamp()
          WHERE id = $1 AND closed_at IS NULL",
        tenant_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Closed, and not for more than 30 days (BR21). `None`: the Lembaga is gone.
pub(in crate::modules::portal::tenants) async fn may_reopen(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<Option<bool>> {
    sqlx::query_scalar!(
        r#"SELECT COALESCE(closed_at >= clock_timestamp() - interval '30 days', FALSE) AS "may!"
             FROM tenants WHERE id = $1"#,
        tenant_id,
    )
    .fetch_optional(db)
    .await
}

pub(in crate::modules::portal::tenants) async fn reopen_tenant(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE tenants SET closed_at = NULL, updated_at = clock_timestamp() WHERE id = $1",
        tenant_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub(in crate::modules::portal::tenants) async fn owner_accounts(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT account_id FROM portal_members WHERE tenant_id = $1 AND 'owner' = ANY (roles)",
        tenant_id,
    )
    .fetch_all(db)
    .await
}

/// Ends every open invitation of the Lembaga. Returns their ids.
pub(in crate::modules::portal::tenants) async fn withdraw_open_invitations(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "UPDATE portal_invitations
            SET status = 'withdrawn', ended_at = clock_timestamp(), updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND status = 'open'
         RETURNING id",
        tenant_id,
    )
    .fetch_all(db)
    .await
}
