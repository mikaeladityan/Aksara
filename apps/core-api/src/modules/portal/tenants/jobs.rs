//! The mail jobs of this module: queue names and payloads. A payload holds ids only (J04). The worker
//! side reloads the data; it comes with the mails of the module.

use platform::{jobs::JobQueue, outbox::DispatchError};
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::portal::auth::push_job;

pub(super) const INVITATION_MAIL_QUEUE: &str = "portal_tenants.invitation_mail";

pub(super) const CLOSED_MAIL_QUEUE: &str = "portal_tenants.closed_mail";

/// One mail to one Pemilik of a closed Lembaga (BR20).
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct ClosedMailJob {
    pub tenant_id: Uuid,
    pub account_id: Uuid,
    pub mail_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct InvitationMailJob {
    /// The Lembaga of the invitation: the worker reads it in `begin_tenant`.
    pub tenant_id: Uuid,
    pub invitation_id: Uuid,
    pub mail_id: Uuid,
}

/// Every push uses the outbox id as the idempotency key (J03).
#[derive(Clone)]
pub(crate) struct TenantQueues {
    invitation_mail: JobQueue<InvitationMailJob>,
    closed_mail: JobQueue<ClosedMailJob>,
}

impl TenantQueues {
    pub(crate) fn new(redis: &ConnectionManager) -> Self {
        Self {
            invitation_mail: JobQueue::new(redis.clone(), INVITATION_MAIL_QUEUE),
            closed_mail: JobQueue::new(redis.clone(), CLOSED_MAIL_QUEUE),
        }
    }

    /// Hands one outbox row of this module to its queue. `UnknownQueue` for any other name.
    pub(crate) async fn push(
        &self,
        queue: &str,
        key: Uuid,
        payload: serde_json::Value,
    ) -> Result<(), DispatchError> {
        match queue {
            INVITATION_MAIL_QUEUE => push_job(&self.invitation_mail, key, payload).await,
            CLOSED_MAIL_QUEUE => push_job(&self.closed_mail, key, payload).await,
            _ => Err(DispatchError::UnknownQueue(queue.to_owned())),
        }
    }
}
