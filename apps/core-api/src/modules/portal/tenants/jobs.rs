//! The mail jobs of this module: queue names, payloads, and workers. A payload holds ids only (J04); the
//! worker reloads the data. Each mail has its own `mail_id` (J03). A refused mail waits as in portal/auth.

use apalis::prelude::{
    Attempt, BackendExt, BoxDynError, Data, Monitor, WorkerBuilder, WorkerBuilderExt,
};
use platform::{jobs::JobQueue, outbox::DispatchError};
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::mail::TenantMailService;
use crate::modules::portal::auth::{Retry, is_first, mail_worker, push_job, settle};

pub(super) const INVITATION_MAIL_QUEUE: &str = "portal_tenants.invitation_mail";

pub(super) const CLOSED_MAIL_QUEUE: &str = "portal_tenants.closed_mail";

/// One mail to one Pemilik of a closed Lembaga (BR20).
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct ClosedMailJob {
    pub tenant_id: Uuid,
    pub account_id: Uuid,
    pub mail_id: Uuid,
    /// Refusals of the mail server so far.
    #[serde(default, skip_serializing_if = "is_first")]
    pub tries: u8,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct InvitationMailJob {
    /// The Lembaga of the invitation: the worker reads it in `begin_tenant`.
    pub tenant_id: Uuid,
    pub invitation_id: Uuid,
    pub mail_id: Uuid,
    /// Refusals of the mail server so far.
    #[serde(default, skip_serializing_if = "is_first")]
    pub tries: u8,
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

/// Registers the two mail workers (J01, J12).
pub(crate) fn register_tenant_mail_workers(
    monitor: Monitor,
    queues: &TenantQueues,
    service: &TenantMailService,
) -> Monitor {
    let monitor = mail_worker!(
        monitor,
        queues,
        service,
        invitation_mail,
        INVITATION_MAIL_QUEUE,
        invitation_mail
    );
    mail_worker!(
        monitor,
        queues,
        service,
        closed_mail,
        CLOSED_MAIL_QUEUE,
        closed_mail
    )
}

async fn invitation_mail(
    job: InvitationMailJob,
    service: Data<TenantMailService>,
    attempt: Attempt,
) -> Result<(), BoxDynError> {
    let sent = service
        .send_invitation(job.tenant_id, job.invitation_id, job.mail_id)
        .await;
    let retry = Retry {
        queue: INVITATION_MAIL_QUEUE,
        tries: job.tries,
        next: InvitationMailJob {
            tries: job.tries.saturating_add(1),
            ..job
        },
    };
    settle(service.portal(), &attempt, sent, retry).await
}

async fn closed_mail(
    job: ClosedMailJob,
    service: Data<TenantMailService>,
    attempt: Attempt,
) -> Result<(), BoxDynError> {
    let sent = service.send_closed(job.account_id, job.mail_id).await;
    let retry = Retry {
        queue: CLOSED_MAIL_QUEUE,
        tries: job.tries,
        next: ClosedMailJob {
            tries: job.tries.saturating_add(1),
            ..job
        },
    };
    settle(service.portal(), &attempt, sent, retry).await
}

#[cfg(test)]
mod tests;
