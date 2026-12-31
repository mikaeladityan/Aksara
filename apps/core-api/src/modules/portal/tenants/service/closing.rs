//! Close and reopen of a Lembaga (BR20, BR21, BR25). Both start with the lock of the Lembaga and read
//! the rights again (N3).

use uuid::Uuid;

use super::{
    super::{
        dto::TenantCloseRequest,
        error::TenantError,
        jobs::{CLOSED_MAIL_QUEUE, ClosedMailJob},
        repository,
        roles::{PortalRole, roles_of},
    },
    Member, PortalTenantsService, lock_for_write, require,
};
use crate::{
    modules::portal::auth::PortalSession,
    permission::{Actor, Permission},
};
use platform::{
    audit::{self, AuditEntry},
    db, outbox,
};

const CLOSE: &str = "portal_tenants.close";
const REOPEN: &str = "portal_tenants.reopen";

impl PortalTenantsService {
    /// Closes the active Lembaga: the open invitations end, nothing points to it, and every Pemilik
    /// gets a mail.
    ///
    /// Errors: `NotAMember` when it closed meanwhile; `Forbidden` (BR20); `NameMismatch`.
    pub(in crate::modules::portal::tenants) async fn close(
        &self,
        member: &Member,
        input: TenantCloseRequest,
    ) -> Result<(), TenantError> {
        let tenant_id = member.tenant_id;
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        let fresh = lock_for_write(&mut tx, tenant_id, member.actor.user_id()).await?;
        require(&fresh, Permission::TenantsClose)?;
        let tenant = repository::find_tenant(&mut *tx, tenant_id)
            .await?
            .ok_or(TenantError::NotAMember)?;
        if input.name.trim() != tenant.name {
            return Err(TenantError::NameMismatch);
        }
        repository::close_tenant(&mut *tx, tenant_id).await?;
        let owners = repository::owner_accounts(&mut *tx, tenant_id).await?;
        let withdrawn = repository::withdraw_open_invitations(&mut *tx, tenant_id).await?;
        self.auth.clear_tenant_pointers(&mut tx, tenant_id).await?;
        let jobs: Vec<ClosedMailJob> = owners
            .into_iter()
            .map(|account_id| ClosedMailJob {
                tenant_id,
                account_id,
                mail_id: Uuid::now_v7(),
                tries: 0,
            })
            .collect();
        outbox::enqueue_many(&mut *tx, CLOSED_MAIL_QUEUE, &jobs).await?;
        let entry = AuditEntry::new(&fresh.actor, CLOSE, tenant_id)
            .for_tenant(tenant_id)
            .with_payload(serde_json::json!({
                "reason": input.reason.trim(),
                "withdrawn_invitation_ids": withdrawn,
            }));
        audit::record(&mut *tx, entry).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Opens a closed Lembaga again. It does not become active.
    ///
    /// Errors: `NotAMember` for a Lembaga that is gone, or where the caller is no Pemilik;
    /// `InvalidState` for an open one, or one closed more than 30 days ago (BR21).
    pub(in crate::modules::portal::tenants) async fn reopen(
        &self,
        session: &PortalSession,
        tenant_id: Uuid,
    ) -> Result<(), TenantError> {
        let account_id = session.account_id();
        // The id comes from the request, so the own membership is found first (ADR 0022).
        let mut read = db::begin_account(&self.db, account_id, session.email()).await?;
        let found = repository::find_own_roles(&mut *read, tenant_id, account_id).await?;
        read.commit().await?;
        require_owner(found)?;

        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        repository::lock_open_tenant(&mut tx, tenant_id).await?;
        // A statement of its own: the clock is read after the wait for the lock (L008).
        let may_reopen = repository::may_reopen(&mut *tx, tenant_id)
            .await?
            .ok_or(TenantError::NotAMember)?;
        require_owner(repository::find_own_roles(&mut *tx, tenant_id, account_id).await?)?;
        if !may_reopen {
            return Err(TenantError::InvalidState);
        }
        repository::reopen_tenant(&mut *tx, tenant_id).await?;
        let actor = Actor::new(account_id, [], false);
        let entry = AuditEntry::new(&actor, REOPEN, tenant_id).for_tenant(tenant_id);
        audit::record(&mut *tx, entry).await?;
        tx.commit().await?;
        Ok(())
    }
}

/// The reopen of a closed Lembaga belongs to its Pemilik; for everybody else it does not exist.
fn require_owner(roles: Option<Vec<String>>) -> Result<(), TenantError> {
    match roles {
        Some(roles) if roles_of(&roles).contains(&PortalRole::Owner) => Ok(()),
        _ => Err(TenantError::NotAMember),
    }
}
