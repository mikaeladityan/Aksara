//! SQL of the Lembaga tables (A05). A function with a `tenant_id` runs inside `begin_tenant`; the
//! own-row reads run inside `begin_account` (ADR 0022). Each query still filters (S09).

mod closing;
mod invitations;
mod members;
mod retention;

pub(super) use closing::{
    close_tenant, find_own_roles, may_reopen, owner_accounts, reopen_tenant,
    withdraw_open_invitations,
};
pub(super) use invitations::{
    end_invitation, expire_invitation_of, find_invitation, find_own_invitation,
    has_member_with_email, has_open_invitation, insert_invitation, insert_member, insert_send,
    list_invitations, list_own_invitations, renew_invitation, send_wait_secs,
};
pub(super) use members::{
    count_owners, delete_member, find_member, find_member_of_account, list_members,
    set_list_tenant, set_roles, withdraw_invitations_of,
};
pub(super) use retention::{
    closed_past_limit, delete_ended_invitations, delete_old_sends, delete_tenant,
    expire_invitations, find_invitation_mail, is_past_limit, tenants_after,
};

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use super::model::{NewTenant, OwnTenantRow, TenantRow};

/// The seats of Pemilik that the account holds, closed Lembaga included (BR2).
pub(super) async fn taken_owner_slots(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
) -> sqlx::Result<Vec<i16>> {
    sqlx::query_scalar!(
        r#"SELECT owner_slot AS "slot!" FROM portal_members
            WHERE account_id = $1 AND owner_slot IS NOT NULL"#,
        account_id,
    )
    .fetch_all(db)
    .await
}

pub(super) async fn insert_tenant(
    db: impl PgExecutor<'_>,
    tenant: &NewTenant<'_>,
) -> sqlx::Result<TenantRow> {
    sqlx::query_as!(
        TenantRow,
        "INSERT INTO tenants (id, name, kind, city_code) VALUES ($1, $2, $3, $4)
         RETURNING id, name, kind, city_code, version, created_at",
        tenant.id,
        tenant.name,
        tenant.kind,
        tenant.city_code,
    )
    .fetch_one(db)
    .await
}

/// The creator as Pemilik with one seat of BR2.
pub(super) async fn insert_owner(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    account_id: Uuid,
    slot: i16,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO portal_members (tenant_id, id, account_id, roles, owner_slot)
         VALUES ($1, $2, $3, ARRAY['owner'], $4)",
        tenant_id,
        Uuid::now_v7(),
        account_id,
        slot,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// The roles of the account in an open Lembaga. `None`: no member, or closed.
pub(super) async fn find_roles(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    account_id: Uuid,
) -> sqlx::Result<Option<Vec<String>>> {
    sqlx::query_scalar!(
        "SELECT m.roles FROM portal_members m
           JOIN tenants t ON t.id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.account_id = $2 AND t.closed_at IS NULL",
        tenant_id,
        account_id,
    )
    .fetch_optional(db)
    .await
}

/// Locks the Lembaga for the rest of the transaction: every write starts here (docs/modules/lembaga/data.md).
/// `false` when it is gone or closed. The lock waits, so the state is read after it.
pub(super) async fn lock_open_tenant(
    conn: &mut PgConnection,
    tenant_id: Uuid,
) -> sqlx::Result<bool> {
    let open = sqlx::query_scalar!(
        r#"SELECT (closed_at IS NULL) AS "open!" FROM tenants WHERE id = $1 FOR NO KEY UPDATE"#,
        tenant_id,
    )
    .fetch_optional(conn)
    .await?;
    Ok(open == Some(true))
}

pub(super) async fn find_tenant(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<Option<TenantRow>> {
    sqlx::query_as!(
        TenantRow,
        "SELECT id, name, kind, city_code, version, created_at FROM tenants
          WHERE id = $1 AND closed_at IS NULL",
        tenant_id,
    )
    .fetch_optional(db)
    .await
}

/// One conditional UPDATE: `None` when the version is old (D12).
pub(super) async fn update_tenant(
    db: impl PgExecutor<'_>,
    tenant: &NewTenant<'_>,
    version: i32,
) -> sqlx::Result<Option<TenantRow>> {
    sqlx::query_as!(
        TenantRow,
        "UPDATE tenants SET name = $2, kind = $3, city_code = $4, version = version + 1,
                updated_at = clock_timestamp()
          WHERE id = $1 AND version = $5
         RETURNING id, name, kind, city_code, version, created_at",
        tenant.id,
        tenant.name,
        tenant.kind,
        tenant.city_code,
        version,
    )
    .fetch_optional(db)
    .await
}

/// The Lembaga of one account, at most `limit`; the active one first, so the limit never drops it.
/// A closed one only for its Pemilik (BR20).
pub(super) async fn list_own(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    active: Option<Uuid>,
    limit: i64,
) -> sqlx::Result<Vec<OwnTenantRow>> {
    sqlx::query_as!(
        OwnTenantRow,
        r#"SELECT t.id, t.name, t.kind, t.city_code, m.roles,
                  t.closed_at + interval '30 days' AS delete_after
             FROM portal_members m
             JOIN tenants t ON t.id = m.tenant_id
            WHERE m.account_id = $1 AND (t.closed_at IS NULL OR 'owner' = ANY (m.roles))
            ORDER BY (t.id = $2) DESC NULLS LAST, lower(t.name), t.id
            LIMIT $3"#,
        account_id,
        active,
        limit,
    )
    .fetch_all(db)
    .await
}
