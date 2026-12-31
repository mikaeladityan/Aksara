//! The daily cleanup of the Lembaga tables (BR12, BR21; docs/modules/lembaga/data.md, D11). The
//! invitations and the sends live behind row level security, so the job works one Lembaga at a time.
//! A failure of one is logged and does not stop the next; the next run takes it again (N7).

use platform::{
    audit::{self, AuditEntry},
    db,
};
use uuid::Uuid;

use super::{super::repository, PortalTenantsService};
use crate::permission::Actor;

/// Lembaga of one read, and rows of one statement (S22).
const BATCH: i64 = 1_000;
const DELETE: &str = "portal_tenants.delete";

impl PortalTenantsService {
    /// Deletes each Lembaga closed for more than 30 days, then ends and deletes the old invitations
    /// and sends of the others. Returns the count of the changed and deleted rows.
    ///
    /// Errors: only when the list of the Lembaga cannot be read.
    pub(crate) async fn purge_expired(&self) -> sqlx::Result<u64> {
        let mut total = 0;
        let mut after = Uuid::nil();
        loop {
            let ids = repository::closed_past_limit(&self.db, after, BATCH).await?;
            let Some(&last) = ids.last() else { break };
            after = last;
            for tenant_id in ids {
                match self.delete_closed(tenant_id).await {
                    Ok(rows) => total += rows,
                    Err(error) => {
                        tracing::error!(%tenant_id, %error, "a closed lembaga was not deleted");
                    }
                }
            }
        }
        let mut after = Uuid::nil();
        loop {
            let ids = repository::tenants_after(&self.db, after, BATCH).await?;
            let Some(&last) = ids.last() else { break };
            after = last;
            for tenant_id in ids {
                match self.clean_invitations(tenant_id).await {
                    Ok(rows) => total += rows,
                    Err(error) => {
                        tracing::error!(%tenant_id, %error, "the old invitations were not cleaned");
                    }
                }
            }
        }
        Ok(total)
    }

    /// One transaction: lock the Lembaga, read its age again, delete, audit. A reopen that got the
    /// lock first keeps everything (AB16).
    async fn delete_closed(&self, tenant_id: Uuid) -> sqlx::Result<u64> {
        let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
        repository::lock_open_tenant(&mut tx, tenant_id).await?;
        // A statement of its own: the clock is read after the wait for the lock (L008).
        if !repository::is_past_limit(&mut *tx, tenant_id).await? {
            return Ok(0);
        }
        let rows = repository::delete_tenant(&mut tx, tenant_id).await?;
        let actor = Actor::system();
        let entry = AuditEntry::new(&actor, DELETE, tenant_id).for_tenant(tenant_id);
        audit::record(&mut *tx, entry).await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// Batches with a transaction of their own, each behind the lock of the Lembaga like every write
    /// (N3).
    async fn clean_invitations(&self, tenant_id: Uuid) -> sqlx::Result<u64> {
        let mut total = 0;
        loop {
            let mut tx = db::begin_tenant(&self.db, tenant_id).await?;
            repository::lock_open_tenant(&mut tx, tenant_id).await?;
            let expired = repository::expire_invitations(&mut *tx, tenant_id, BATCH).await?;
            let ended = repository::delete_ended_invitations(&mut *tx, tenant_id, BATCH).await?;
            let sends = repository::delete_old_sends(&mut *tx, tenant_id, BATCH).await?;
            tx.commit().await?;
            let rows = expired + ended + sends;
            if rows == 0 {
                return Ok(total);
            }
            total += rows;
        }
    }
}
