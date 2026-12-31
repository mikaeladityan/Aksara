//! SQL of the member routes (A05). Each query runs inside `begin_tenant` or after `set_list_tenant`,
//! and filters by Tenant (S09).

use sqlx::{PgConnection, PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use super::super::model::{MemberPage, MemberRow, NewRoles};

/// The setting of the row level security for a list read: its transaction is read-only, so it is
/// set here and not by `begin_tenant` (D16, ADR 0011).
pub(in crate::modules::portal::tenants) async fn set_list_tenant(
    conn: &mut PgConnection,
    tenant_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        r#"SELECT set_config('app.tenant_id', $1, true) AS "tenant!""#,
        tenant_id.to_string(),
    )
    .fetch_one(conn)
    .await?;
    Ok(())
}

/// One page of members, plus one row that tells whether another page exists.
pub(in crate::modules::portal::tenants) async fn list_members(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    page: MemberPage<'_>,
) -> sqlx::Result<Vec<MemberRow>> {
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT id, account_id, name, email, roles, owner_slot, version, joined_at, name_key FROM (
             SELECT m.id, m.account_id, a.name, a.email, m.roles, m.owner_slot, m.version,
                    m.created_at AS joined_at, lower(a.name) AS name_key
               FROM portal_members m
               JOIN portal_accounts a ON a.id = m.account_id
              WHERE m.tenant_id = ",
    );
    qb.push_bind(tenant_id);
    qb.push(") AS members WHERE TRUE");
    if let Some(role) = page.role {
        qb.push(" AND ")
            .push_bind(role.to_owned())
            .push(" = ANY (roles)");
    }
    if let Some(cursor) = page.cursor {
        cursor.push_after(&mut qb, page.sort);
    }
    page.sort.push_order_and_limit(&mut qb, page.limit);
    qb.build_query_as().fetch_all(conn).await
}

pub(in crate::modules::portal::tenants) async fn find_member(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    member_id: Uuid,
) -> sqlx::Result<Option<MemberRow>> {
    sqlx::query_as!(
        MemberRow,
        r#"SELECT m.id, m.account_id, a.name, a.email, m.roles, m.owner_slot, m.version,
                  m.created_at AS joined_at, lower(a.name) AS "name_key!"
             FROM portal_members m
             JOIN portal_accounts a ON a.id = m.account_id
            WHERE m.tenant_id = $1 AND m.id = $2"#,
        tenant_id,
        member_id,
    )
    .fetch_optional(db)
    .await
}

pub(in crate::modules::portal::tenants) async fn find_member_of_account(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    account_id: Uuid,
) -> sqlx::Result<Option<MemberRow>> {
    sqlx::query_as!(
        MemberRow,
        r#"SELECT m.id, m.account_id, a.name, a.email, m.roles, m.owner_slot, m.version,
                  m.created_at AS joined_at, lower(a.name) AS "name_key!"
             FROM portal_members m
             JOIN portal_accounts a ON a.id = m.account_id
            WHERE m.tenant_id = $1 AND m.account_id = $2"#,
        tenant_id,
        account_id,
    )
    .fetch_optional(db)
    .await
}

pub(in crate::modules::portal::tenants) async fn count_owners(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM portal_members
            WHERE tenant_id = $1 AND 'owner' = ANY (roles)"#,
        tenant_id,
    )
    .fetch_one(db)
    .await
}

/// One conditional UPDATE: `None` when the version is old (D12).
pub(in crate::modules::portal::tenants) async fn set_roles(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    new: NewRoles<'_>,
) -> sqlx::Result<Option<i32>> {
    sqlx::query_scalar!(
        "UPDATE portal_members
            SET roles = $3, owner_slot = $4, version = version + 1, updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND id = $2 AND version = $5
         RETURNING version",
        tenant_id,
        new.member_id,
        new.roles,
        new.owner_slot,
        new.version,
    )
    .fetch_optional(db)
    .await
}

pub(in crate::modules::portal::tenants) async fn delete_member(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    member_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM portal_members WHERE tenant_id = $1 AND id = $2",
        tenant_id,
        member_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Ends the open invitations that `inviter` may not give any more (BR14). Returns their ids.
pub(in crate::modules::portal::tenants) async fn withdraw_invitations_of(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    inviter: Uuid,
    may_invite: bool,
    may_give_high_role: bool,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "UPDATE portal_invitations
            SET status = 'withdrawn', ended_at = clock_timestamp(), updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND invited_by = $2 AND status = 'open'
            AND (NOT $3 OR (NOT $4 AND roles && ARRAY['owner', 'admin']))
         RETURNING id",
        tenant_id,
        inviter,
        may_invite,
        may_give_high_role,
    )
    .fetch_all(db)
    .await
}
