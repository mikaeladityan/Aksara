//! SQL of the invitation routes (A05). A function with a `tenant_id` runs inside `begin_tenant` or after
//! `set_list_tenant`; the own-row reads run inside `begin_account` (ADR 0022). Each query still filters
//! (S09). A time that is written after a lock wait comes from `clock_timestamp()` (L008).

use sqlx::{PgConnection, PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use super::super::model::{InvitationPage, InvitationRow, NewInvitation, OwnInvitationRow};

/// One page of the open invitations in time, plus one row that tells whether another page exists.
pub(in crate::modules::portal::tenants) async fn list_invitations(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    page: InvitationPage<'_>,
) -> sqlx::Result<Vec<InvitationRow>> {
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT id, email, roles, inviter_name, expires_at FROM (
             SELECT i.id, i.email, i.roles, a.name AS inviter_name, i.expires_at
               FROM portal_invitations i
               JOIN portal_accounts a ON a.id = i.invited_by
              WHERE i.status = 'open' AND i.expires_at > now() AND i.tenant_id = ",
    );
    qb.push_bind(tenant_id);
    qb.push(") AS invitations WHERE TRUE");
    if let Some(cursor) = page.cursor {
        cursor.push_after(&mut qb, page.sort);
    }
    page.sort.push_order_and_limit(&mut qb, page.limit);
    qb.build_query_as().fetch_all(conn).await
}

/// One invitation with its state. `live`: open and not expired.
#[derive(Debug)]
pub(in crate::modules::portal::tenants) struct InvitationState {
    pub email: String,
    pub roles: Vec<String>,
    pub live: bool,
}

pub(in crate::modules::portal::tenants) async fn find_invitation(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    id: Uuid,
) -> sqlx::Result<Option<InvitationState>> {
    sqlx::query_as!(
        InvitationState,
        r#"SELECT email, roles,
                  (status = 'open' AND expires_at > clock_timestamp()) AS "live!"
             FROM portal_invitations
            WHERE tenant_id = $1 AND id = $2"#,
        tenant_id,
        id,
    )
    .fetch_optional(db)
    .await
}

/// Ends an open invitation of this email that is past its time, so the partial unique key is free.
pub(in crate::modules::portal::tenants) async fn expire_invitation_of(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    email: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE portal_invitations
            SET status = 'expired', ended_at = clock_timestamp(), updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND email = $2 AND status = 'open' AND expires_at <= clock_timestamp()",
        tenant_id,
        email,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub(in crate::modules::portal::tenants) async fn has_member_with_email(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    email: &str,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM portal_members m
                 JOIN portal_accounts a ON a.id = m.account_id
                WHERE m.tenant_id = $1 AND a.email = $2) AS "found!""#,
        tenant_id,
        email,
    )
    .fetch_one(db)
    .await
}

pub(in crate::modules::portal::tenants) async fn has_open_invitation(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    email: &str,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM portal_invitations
                WHERE tenant_id = $1 AND email = $2 AND status = 'open') AS "found!""#,
        tenant_id,
        email,
    )
    .fetch_one(db)
    .await
}

/// The seconds until another mail may leave, when `limit` mails left in the last 24 hours (BR8).
/// Run it under the lock of the Lembaga.
pub(in crate::modules::portal::tenants) async fn send_wait_secs(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    limit: i64,
) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar!(
        r#"SELECT greatest(1, ceil(extract(epoch FROM
                      sent_at + interval '24 hours' - clock_timestamp())))::bigint AS "wait!"
             FROM portal_invitation_sends
            WHERE tenant_id = $1 AND sent_at > clock_timestamp() - interval '24 hours'
            ORDER BY sent_at DESC
           OFFSET $2::bigint - 1 LIMIT 1"#,
        tenant_id,
        limit,
    )
    .fetch_optional(db)
    .await
}

pub(in crate::modules::portal::tenants) async fn insert_send(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO portal_invitation_sends (tenant_id, id, sent_at)
         VALUES ($1, $2, clock_timestamp())",
        tenant_id,
        Uuid::now_v7(),
    )
    .execute(db)
    .await?;
    Ok(())
}

/// A new open invitation for 7 days (BR12).
pub(in crate::modules::portal::tenants) async fn insert_invitation(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    new: NewInvitation<'_>,
) -> sqlx::Result<InvitationRow> {
    sqlx::query_as!(
        InvitationRow,
        r#"INSERT INTO portal_invitations (tenant_id, id, email, roles, invited_by, expires_at)
           VALUES ($1, $2, $3, $4, $5, clock_timestamp() + interval '7 days')
           RETURNING id, email, roles, expires_at,
                     (SELECT name FROM portal_accounts WHERE id = $5) AS "inviter_name!""#,
        tenant_id,
        new.id,
        new.email,
        new.roles,
        new.invited_by,
    )
    .fetch_one(db)
    .await
}

/// Seven new days for a live invitation. `false`: it ended.
pub(in crate::modules::portal::tenants) async fn renew_invitation(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    id: Uuid,
) -> sqlx::Result<bool> {
    let done = sqlx::query!(
        "UPDATE portal_invitations
            SET expires_at = clock_timestamp() + interval '7 days', updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND id = $2 AND status = 'open' AND expires_at > clock_timestamp()",
        tenant_id,
        id,
    )
    .execute(db)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Ends a live invitation as `status`, in one conditional UPDATE (D12). Returns its roles; `None`: it
/// ended before.
pub(in crate::modules::portal::tenants) async fn end_invitation(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    id: Uuid,
    status: &str,
) -> sqlx::Result<Option<Vec<String>>> {
    sqlx::query_scalar!(
        "UPDATE portal_invitations
            SET status = $3, ended_at = clock_timestamp(), updated_at = clock_timestamp()
          WHERE tenant_id = $1 AND id = $2 AND status = 'open' AND expires_at > clock_timestamp()
         RETURNING roles",
        tenant_id,
        id,
        status,
    )
    .fetch_optional(db)
    .await
}

/// A member from an accepted invitation.
pub(in crate::modules::portal::tenants) async fn insert_member(
    db: impl PgExecutor<'_>,
    tenant_id: Uuid,
    account_id: Uuid,
    roles: &[String],
    owner_slot: Option<i16>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO portal_members (tenant_id, id, account_id, roles, owner_slot)
         VALUES ($1, $2, $3, $4, $5)",
        tenant_id,
        Uuid::now_v7(),
        account_id,
        roles,
        owner_slot,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// The live invitations of the own email, the one that ends first at the top (BR11).
pub(in crate::modules::portal::tenants) async fn list_own_invitations(
    db: impl PgExecutor<'_>,
    email: &str,
    limit: i64,
) -> sqlx::Result<Vec<OwnInvitationRow>> {
    sqlx::query_as!(
        OwnInvitationRow,
        r#"SELECT i.id, i.tenant_id, t.name AS tenant_name, t.kind, t.city_code,
                  a.name AS inviter_name, i.roles, i.expires_at, TRUE AS "live!"
             FROM portal_invitations i
             JOIN tenants t ON t.id = i.tenant_id
             JOIN portal_accounts a ON a.id = i.invited_by
            WHERE i.email = $1 AND i.status = 'open' AND i.expires_at > clock_timestamp()
              AND t.closed_at IS NULL
            ORDER BY i.expires_at, i.id
            LIMIT $2"#,
        email,
        limit,
    )
    .fetch_all(db)
    .await
}

/// One invitation of the own email in any state (BR11).
pub(in crate::modules::portal::tenants) async fn find_own_invitation(
    db: impl PgExecutor<'_>,
    email: &str,
    id: Uuid,
) -> sqlx::Result<Option<OwnInvitationRow>> {
    sqlx::query_as!(
        OwnInvitationRow,
        r#"SELECT i.id, i.tenant_id, t.name AS tenant_name, t.kind, t.city_code,
                  a.name AS inviter_name, i.roles, i.expires_at,
                  (i.status = 'open' AND i.expires_at > clock_timestamp()
                   AND t.closed_at IS NULL) AS "live!"
             FROM portal_invitations i
             JOIN tenants t ON t.id = i.tenant_id
             JOIN portal_accounts a ON a.id = i.invited_by
            WHERE i.email = $1 AND i.id = $2"#,
        email,
        id,
    )
    .fetch_optional(db)
    .await
}
