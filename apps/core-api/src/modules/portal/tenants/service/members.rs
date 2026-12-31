//! Member rules (BR2, BR4 to BR6, BR14, BR16 to BR18, BR25). Every write starts with the lock of the
//! Lembaga and reads the rights again (N3).

use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    super::{
        dto::{
            TenantMemberDto, TenantMemberListQuery, TenantMemberRolesRequest, TenantReasonRequest,
        },
        error::TenantError,
        model::{MemberPage, MemberRow, MemberSort, NewRoles},
        repository,
        roles::{PortalRole, permissions_of, roles_of},
    },
    Member, OWNER_SLOTS, PortalTenantsService, SEAT_TRIES, is_seat_taken, lock_for_write, require,
};
use crate::permission::Permission;
use platform::{
    audit::{self, AuditEntry},
    db,
    pagination::{Cursor, CursorPage, Sort, SortDir, limit},
};

const LAST_OWNER_KEY: &str = "portal_members_last_owner_ck";
const DEFAULT_SORT: Sort<MemberSort> = Sort {
    key: MemberSort::Name,
    dir: SortDir::Asc,
};

impl PortalTenantsService {
    /// Errors: `Page` for an unknown sort or a bad cursor.
    pub(in crate::modules::portal::tenants) async fn list_members(
        &self,
        member: &Member,
        query: TenantMemberListQuery,
    ) -> Result<CursorPage<TenantMemberDto>, TenantError> {
        let sort = Sort::parse(query.sort.as_deref(), DEFAULT_SORT)?;
        let cursor = query
            .cursor
            .as_deref()
            .map(|raw| Cursor::decode(raw, sort))
            .transpose()?;
        let size = limit(query.limit);
        let mut tx = db::begin_list_read(&self.db).await?;
        repository::set_list_tenant(&mut tx, member.tenant_id).await?;
        let part = MemberPage {
            role: query.role.map(PortalRole::code),
            sort,
            cursor: cursor.as_ref(),
            limit: size,
        };
        let rows = repository::list_members(&mut tx, member.tenant_id, part).await?;
        tx.commit().await?;
        let page =
            CursorPage::from_rows(rows, size, sort, |row| (row.sort_value(sort.key), row.id))?;
        Ok(page.map(member_dto))
    }

    /// Replaces the roles of a member.
    ///
    /// Errors: `Forbidden` for a high role without `members:admin` (BR5); `MemberNotFound`;
    /// `StaleVersion` (BR24); `LastOwner` (BR6); `OwnerLimit` (BR2).
    pub(in crate::modules::portal::tenants) async fn change_roles(
        &self,
        member: &Member,
        member_id: Uuid,
        input: TenantMemberRolesRequest,
    ) -> Result<TenantMemberDto, TenantError> {
        let tenant_id = member.tenant_id;
        let new_roles: Vec<String> = input
            .roles
            .iter()
            .map(|role| role.code().to_owned())
            .collect();
        for _ in 0..SEAT_TRIES {
            let seat = self.free_seat_for(member, member_id, &input.roles).await?;
            let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
            let fresh = lock_for_write(&mut tx, tenant_id, member.actor.user_id()).await?;
            let (target, slot) = check_change(&mut tx, &fresh, member_id, &input, seat).await?;
            let new = NewRoles {
                member_id,
                roles: &new_roles,
                owner_slot: slot,
                version: input.version,
            };
            let version = match repository::set_roles(&mut *tx, tenant_id, new).await {
                Err(error) if is_seat_taken(&error) => continue,
                other => other?.ok_or(TenantError::StaleVersion)?,
            };
            let keys = permissions_of(&input.roles);
            let withdrawn = repository::withdraw_invitations_of(
                &mut *tx,
                tenant_id,
                target.account_id,
                keys.contains(&Permission::MembersWrite),
                keys.contains(&Permission::MembersAdmin),
            )
            .await?;
            let change = MemberAudit {
                action: "portal_tenants.member_roles",
                member_id,
                payload: serde_json::json!({
                    "account_id": target.account_id,
                    "before": target.roles,
                    "after": new_roles,
                    "reason": input.reason.trim(),
                }),
            };
            record_member(&mut tx, &fresh, change, &withdrawn).await?;
            commit(tx).await?;
            return Ok(member_dto(MemberRow {
                roles: new_roles,
                version,
                ..target
            }));
        }
        Err(TenantError::OwnerLimit)
    }

    /// The seat of BR2 that a new Pemilik can take. Seats of an account span Lembaga, so they are read
    /// in the account of the target, outside the tenant transaction. A lost race shows at the insert.
    async fn free_seat_for(
        &self,
        member: &Member,
        member_id: Uuid,
        roles: &[PortalRole],
    ) -> Result<Option<i16>, TenantError> {
        if !roles.contains(&PortalRole::Owner) {
            return Ok(None);
        }
        let mut tx = db::begin_tenant(&self.db, member.tenant_id).await?;
        let target = repository::find_member(&mut *tx, member.tenant_id, member_id).await?;
        tx.commit().await?;
        let Some(target) = target else {
            return Ok(None);
        };
        let mut tx = db::begin_account(&self.db, target.account_id, &target.email).await?;
        let taken = repository::taken_owner_slots(&mut *tx, target.account_id).await?;
        tx.commit().await?;
        Ok(OWNER_SLOTS.into_iter().find(|slot| !taken.contains(slot)))
    }

    /// Removes another member, with a reason (BR25).
    ///
    /// Errors: `OwnMembership` (S14); `Forbidden` (BR5); `MemberNotFound`; `LastOwner` (BR6).
    pub(in crate::modules::portal::tenants) async fn remove(
        &self,
        member: &Member,
        member_id: Uuid,
        input: TenantReasonRequest,
    ) -> Result<(), TenantError> {
        let tenant_id = member.tenant_id;
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        let fresh = lock_for_write(&mut tx, tenant_id, member.actor.user_id()).await?;
        require(&fresh, Permission::MembersWrite)?;
        let target = find_target(&mut tx, tenant_id, member_id).await?;
        if target.account_id == fresh.actor.user_id() {
            return Err(TenantError::OwnMembership);
        }
        require_reach(&fresh, &roles_of(&target.roles), &[])?;
        let change = MemberAudit {
            action: "portal_tenants.member_remove",
            member_id,
            payload: serde_json::json!({
                "account_id": target.account_id,
                "before": target.roles,
                "reason": input.reason.trim(),
            }),
        };
        self.end_membership(&mut tx, &fresh, &target, change)
            .await?;
        commit(tx).await
    }

    /// Ends the own membership (BR18). Errors: `LastOwner`.
    pub(in crate::modules::portal::tenants) async fn leave(
        &self,
        member: &Member,
    ) -> Result<(), TenantError> {
        let tenant_id = member.tenant_id;
        let account_id = member.actor.user_id();
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        let fresh = lock_for_write(&mut tx, tenant_id, account_id).await?;
        let own = repository::find_member_of_account(&mut *tx, tenant_id, account_id)
            .await?
            .ok_or(TenantError::NotAMember)?;
        let change = MemberAudit {
            action: "portal_tenants.member_leave",
            member_id: own.id,
            payload: serde_json::json!({ "account_id": account_id, "before": own.roles }),
        };
        self.end_membership(&mut tx, &fresh, &own, change).await?;
        commit(tx).await
    }

    /// The writes that a removal and a leave share. The caller holds the lock of the Lembaga.
    async fn end_membership(
        &self,
        conn: &mut PgConnection,
        actor: &Member,
        target: &MemberRow,
        change: MemberAudit,
    ) -> Result<(), TenantError> {
        let tenant_id = actor.tenant_id;
        if roles_of(&target.roles).contains(&PortalRole::Owner) {
            require_another_owner(conn, tenant_id).await?;
        }
        repository::delete_member(&mut *conn, tenant_id, target.id).await?;
        let withdrawn = repository::withdraw_invitations_of(
            &mut *conn,
            tenant_id,
            target.account_id,
            false,
            false,
        )
        .await?;
        self.auth
            .clear_active_tenant(conn, target.account_id, tenant_id)
            .await?;
        record_member(conn, actor, change, &withdrawn).await?;
        Ok(())
    }
}

/// The checks of a role change under the lock: the target, the reach (BR5), the version (BR24), the
/// last Pemilik (BR6), and the seat (BR2). Returns the target and its new seat.
async fn check_change(
    conn: &mut PgConnection,
    actor: &Member,
    member_id: Uuid,
    input: &TenantMemberRolesRequest,
    free_seat: Option<i16>,
) -> Result<(MemberRow, Option<i16>), TenantError> {
    require(actor, Permission::MembersWrite)?;
    let target = find_target(conn, actor.tenant_id, member_id).await?;
    let held = roles_of(&target.roles);
    require_reach(actor, &held, &input.roles)?;
    if target.version != input.version {
        return Err(TenantError::StaleVersion);
    }
    let keeps_owner = input.roles.contains(&PortalRole::Owner);
    if held.contains(&PortalRole::Owner) && !keeps_owner {
        require_another_owner(conn, actor.tenant_id).await?;
    }
    let slot = if keeps_owner {
        Some(
            target
                .owner_slot
                .or(free_seat)
                .ok_or(TenantError::OwnerLimit)?,
        )
    } else {
        None
    };
    Ok((target, slot))
}

async fn find_target(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    member_id: Uuid,
) -> Result<MemberRow, TenantError> {
    repository::find_member(&mut *conn, tenant_id, member_id)
        .await?
        .ok_or(TenantError::MemberNotFound)
}

/// BR5: only `members:admin` reaches a Pemilik or an Admin Lembaga, or gives those roles.
pub(super) fn require_reach(
    actor: &Member,
    held: &[PortalRole],
    given: &[PortalRole],
) -> Result<(), TenantError> {
    let high = |role: &PortalRole| matches!(role, PortalRole::Owner | PortalRole::Admin);
    if held.iter().any(high) || given.iter().any(high) {
        require(actor, Permission::MembersAdmin)?;
    }
    Ok(())
}

/// BR6, under the lock of the Lembaga. The deferred trigger is the second protection.
async fn require_another_owner(
    conn: &mut PgConnection,
    tenant_id: Uuid,
) -> Result<(), TenantError> {
    if repository::count_owners(conn, tenant_id).await? < 2 {
        return Err(TenantError::LastOwner);
    }
    Ok(())
}

/// What the audit row of a member change says.
struct MemberAudit {
    action: &'static str,
    member_id: Uuid,
    payload: serde_json::Value,
}

/// One audit row per change (BR23): ids and roles, no name and no email.
async fn record_member(
    conn: &mut PgConnection,
    actor: &Member,
    mut change: MemberAudit,
    withdrawn: &[Uuid],
) -> sqlx::Result<()> {
    if !withdrawn.is_empty()
        && let Some(fields) = change.payload.as_object_mut()
    {
        fields.insert(
            "withdrawn_invitation_ids".to_owned(),
            serde_json::json!(withdrawn),
        );
    }
    let entry = AuditEntry::new(&actor.actor, change.action, change.member_id)
        .for_tenant(actor.tenant_id)
        .with_payload(change.payload);
    audit::record(conn, entry).await
}

/// The trigger of BR6 runs at the commit.
async fn commit(tx: sqlx::Transaction<'_, sqlx::Postgres>) -> Result<(), TenantError> {
    tx.commit().await.map_err(|error| {
        let constraint = error
            .as_database_error()
            .and_then(sqlx::error::DatabaseError::constraint);
        if constraint == Some(LAST_OWNER_KEY) {
            TenantError::LastOwner
        } else {
            TenantError::Db(error)
        }
    })
}

fn member_dto(row: MemberRow) -> TenantMemberDto {
    TenantMemberDto {
        id: row.id,
        roles: roles_of(&row.roles),
        name: row.name,
        email: row.email,
        joined_at: row.joined_at,
        version: row.version,
    }
}
