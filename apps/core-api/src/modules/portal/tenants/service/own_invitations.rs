//! The invitations of the own email (BR11 to BR13). The own row is read in `begin_account`; the write
//! runs in `begin_tenant` of its Lembaga, after the lock (ADR 0022, N3).

use uuid::Uuid;

use super::{
    super::{
        dto::{MyInvitationDetailDto, MyInvitationDto, MyInvitationList, TenantKind},
        error::TenantError,
        model::OwnInvitationRow,
        repository,
        roles::{PortalRole, roles_of},
    },
    MAX_OWN, OWNER_SLOTS, PortalTenantsService, SEAT_TRIES, city_name, is_seat_taken,
};
use crate::{modules::portal::auth::PortalSession, permission::Actor};
use platform::{
    audit::{self, AuditEntry},
    db,
};

const ACCEPT: &str = "portal_tenants.accept";
const DECLINE: &str = "portal_tenants.decline";

impl PortalTenantsService {
    pub(in crate::modules::portal::tenants) async fn own_invitations(
        &self,
        session: &PortalSession,
    ) -> Result<MyInvitationList, TenantError> {
        let mut tx = db::begin_account(&self.db, session.account_id(), session.email()).await?;
        let rows = repository::list_own_invitations(&mut *tx, session.email(), MAX_OWN).await?;
        tx.commit().await?;
        Ok(MyInvitationList {
            items: rows
                .into_iter()
                .map(|row| MyInvitationDto {
                    id: row.id,
                    roles: roles_of(&row.roles),
                    tenant_name: row.tenant_name,
                    expires_at: row.expires_at,
                })
                .collect(),
        })
    }

    /// Errors: `InvitationNotFound` for another email, and for an ended invitation.
    pub(in crate::modules::portal::tenants) async fn own_invitation(
        &self,
        session: &PortalSession,
        id: Uuid,
    ) -> Result<MyInvitationDetailDto, TenantError> {
        let row = self.find_own(session, id).await?;
        if !row.live {
            return Err(TenantError::InvitationNotFound);
        }
        Ok(MyInvitationDetailDto {
            id: row.id,
            kind: TenantKind::from_code(&row.kind),
            city: city_name(&row.city_code),
            roles: roles_of(&row.roles),
            tenant_name: row.tenant_name,
            inviter_name: row.inviter_name,
            expires_at: row.expires_at,
        })
    }

    /// Makes the caller a member and the Lembaga the active one (BR4, BR17).
    ///
    /// Errors: `InvitationNotFound` for another email, or a Lembaga that closed meanwhile;
    /// `InvitationEnded`, also for an account that is a member already; `OwnerLimit` (BR2), and the
    /// invitation stays open.
    pub(in crate::modules::portal::tenants) async fn accept(
        &self,
        session: &PortalSession,
        id: Uuid,
    ) -> Result<(), TenantError> {
        let found = self.find_own(session, id).await?;
        if !found.live {
            return Err(TenantError::InvitationEnded);
        }
        let tenant_id = found.tenant_id;
        let account_id = session.account_id();
        let actor = Actor::new(account_id, [], false);
        let owner = roles_of(&found.roles).contains(&PortalRole::Owner);
        for _ in 0..SEAT_TRIES {
            // Seats span Lembaga, so they are read in the account, before the tenant transaction.
            let slot = if owner {
                let taken = self.taken_slots(session).await?;
                OWNER_SLOTS.into_iter().find(|slot| !taken.contains(slot))
            } else {
                None
            };
            let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
            if !repository::lock_open_tenant(&mut tx, tenant_id).await? {
                return Err(TenantError::InvitationNotFound);
            }
            let member =
                repository::find_member_of_account(&mut *tx, tenant_id, account_id).await?;
            let status = if member.is_some() {
                "withdrawn"
            } else {
                "accepted"
            };
            let roles = repository::end_invitation(&mut *tx, tenant_id, id, status)
                .await?
                .ok_or(TenantError::InvitationEnded)?;
            if member.is_some() {
                let entry = AuditEntry::new(&actor, "portal_tenants.withdraw", id)
                    .for_tenant(tenant_id)
                    .with_payload(serde_json::json!({ "reason": "already_member" }));
                audit::record(&mut *tx, entry).await?;
                tx.commit().await?;
                return Err(TenantError::InvitationEnded);
            }
            // Dropping the transaction keeps the invitation open.
            if owner && slot.is_none() {
                return Err(TenantError::OwnerLimit);
            }
            match repository::insert_member(&mut *tx, tenant_id, account_id, &roles, slot).await {
                Err(error) if is_seat_taken(&error) => continue,
                other => other?,
            }
            self.auth
                .set_active_tenant(&mut tx, session, tenant_id)
                .await?;
            let entry = AuditEntry::new(&actor, ACCEPT, id)
                .for_tenant(tenant_id)
                .with_payload(serde_json::json!({ "account_id": account_id, "roles": roles }));
            audit::record(&mut *tx, entry).await?;
            tx.commit().await?;
            return Ok(());
        }
        Err(TenantError::OwnerLimit)
    }

    /// Errors: `InvitationNotFound` for another email; `InvitationEnded`.
    pub(in crate::modules::portal::tenants) async fn decline(
        &self,
        session: &PortalSession,
        id: Uuid,
    ) -> Result<(), TenantError> {
        let found = self.find_own(session, id).await?;
        if !found.live {
            return Err(TenantError::InvitationEnded);
        }
        let tenant_id = found.tenant_id;
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        if !repository::lock_open_tenant(&mut tx, tenant_id).await? {
            return Err(TenantError::InvitationNotFound);
        }
        repository::end_invitation(&mut *tx, tenant_id, id, "declined")
            .await?
            .ok_or(TenantError::InvitationEnded)?;
        let actor = Actor::new(session.account_id(), [], false);
        let entry = AuditEntry::new(&actor, DECLINE, id).for_tenant(tenant_id);
        audit::record(&mut *tx, entry).await?;
        tx.commit().await?;
        Ok(())
    }

    /// The invitation of the own email, in any state. Errors: `InvitationNotFound`.
    async fn find_own(
        &self,
        session: &PortalSession,
        id: Uuid,
    ) -> Result<OwnInvitationRow, TenantError> {
        let mut tx = db::begin_account(&self.db, session.account_id(), session.email()).await?;
        let row = repository::find_own_invitation(&mut *tx, session.email(), id).await?;
        tx.commit().await?;
        row.ok_or(TenantError::InvitationNotFound)
    }
}
