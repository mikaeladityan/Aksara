//! The mail jobs of this module: queue names and payloads. A payload holds ids only (J04); the
//! worker reloads the data. Each mail has its own `mail_id` (J03).

use std::time::Duration;

use apalis::prelude::{
    Attempt, BackendExt, BoxDynError, Data, Monitor, WorkerBuilder, WorkerBuilderExt,
};
use platform::{
    jobs::{EnqueueOptions, JobQueue, give_up_after, permanent},
    outbox::DispatchError,
};
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

use super::mail::{MailJobError, PortalMailService};

pub(super) const CONFIRMATION_MAIL_QUEUE: &str = "portal_auth.confirmation_mail";
pub(super) const ACCOUNT_EXISTS_MAIL_QUEUE: &str = "portal_auth.account_exists_mail";
pub(super) const RESET_MAIL_QUEUE: &str = "portal_auth.reset_mail";
pub(super) const PASSWORD_CHANGED_MAIL_QUEUE: &str = "portal_auth.password_changed_mail";

/// Bounded by the SMTP server.
pub(crate) const CONCURRENCY: usize = 4;
/// Well above a send: two waits of 5 seconds and three statements (J12).
pub(crate) const JOB_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const POLL_INTERVAL: Duration = Duration::from_secs(1);
/// Pause after each refusal of the mail server, about one hour in total (J05). The queue of its own
/// retries a task within seconds, so a refused mail waits in the outbox instead.
const RETRY_PAUSES: [Duration; 7] = [
    Duration::from_secs(30),
    Duration::from_secs(60),
    Duration::from_secs(2 * 60),
    Duration::from_secs(4 * 60),
    Duration::from_secs(8 * 60),
    Duration::from_secs(16 * 60),
    Duration::from_secs(30 * 60),
];

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct ConfirmationMailJob {
    pub registration_id: Uuid,
    pub mail_id: Uuid,
    /// Refusals of the mail server so far.
    #[serde(default, skip_serializing_if = "is_first")]
    pub tries: u8,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct AccountExistsMailJob {
    pub account_id: Uuid,
    pub mail_id: Uuid,
    /// Refusals of the mail server so far.
    #[serde(default, skip_serializing_if = "is_first")]
    pub tries: u8,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct ResetMailJob {
    pub reset_id: Uuid,
    pub mail_id: Uuid,
    /// Refusals of the mail server so far.
    #[serde(default, skip_serializing_if = "is_first")]
    pub tries: u8,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct PasswordChangedMailJob {
    pub account_id: Uuid,
    pub mail_id: Uuid,
    /// Refusals of the mail server so far.
    #[serde(default, skip_serializing_if = "is_first")]
    pub tries: u8,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the field by reference"
)]
pub(crate) fn is_first(tries: &u8) -> bool {
    *tries == 0
}

/// Every push uses the outbox id as the idempotency key (J03).
#[derive(Clone)]
pub(crate) struct MailQueues {
    confirmation: JobQueue<ConfirmationMailJob>,
    account_exists: JobQueue<AccountExistsMailJob>,
    reset: JobQueue<ResetMailJob>,
    password_changed: JobQueue<PasswordChangedMailJob>,
}

impl MailQueues {
    pub(crate) fn new(redis: &ConnectionManager) -> Self {
        Self {
            confirmation: JobQueue::new(redis.clone(), CONFIRMATION_MAIL_QUEUE),
            account_exists: JobQueue::new(redis.clone(), ACCOUNT_EXISTS_MAIL_QUEUE),
            reset: JobQueue::new(redis.clone(), RESET_MAIL_QUEUE),
            password_changed: JobQueue::new(redis.clone(), PASSWORD_CHANGED_MAIL_QUEUE),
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
            CONFIRMATION_MAIL_QUEUE => push_job(&self.confirmation, key, payload).await,
            ACCOUNT_EXISTS_MAIL_QUEUE => push_job(&self.account_exists, key, payload).await,
            RESET_MAIL_QUEUE => push_job(&self.reset, key, payload).await,
            PASSWORD_CHANGED_MAIL_QUEUE => push_job(&self.password_changed, key, payload).await,
            _ => Err(DispatchError::UnknownQueue(queue.to_owned())),
        }
    }
}

/// Parses the payload and pushes it under the outbox id (J03). The other Portal modules use it too.
pub(crate) async fn push_job<T>(
    queue: &JobQueue<T>,
    key: Uuid,
    payload: serde_json::Value,
) -> Result<(), DispatchError>
where
    T: Serialize + DeserializeOwned + Send + Sync + Unpin + 'static,
{
    let job: T = serde_json::from_value(payload)
        .map_err(|error| DispatchError::Payload(error.to_string()))?;
    let options = EnqueueOptions {
        idempotency_key: Some(key.to_string()),
        delay: None,
    };
    queue
        .enqueue(job, options)
        .await
        .map_err(|error| DispatchError::Push(error.to_string()))
}

/// One worker per queue (J07), with a name of its own per start: apalis keys its heartbeat by the
/// name. The relay pushes on another connection, so the worker polls.
macro_rules! mail_worker {
    ($monitor:expr, $queues:expr, $service:expr, $field:ident, $name:expr, $handler:ident) => {{
        let storage = $queues.$field.storage();
        let service = $service.clone();
        $monitor.register(move |_restarts| {
            WorkerBuilder::new(format!("{}:{}", $name, Uuid::now_v7()).as_str())
                .backend(
                    storage
                        .clone()
                        .poll_with_interval($crate::modules::portal::auth::POLL_INTERVAL),
                )
                .data(service.clone())
                .concurrency($crate::modules::portal::auth::CONCURRENCY)
                .timeout($crate::modules::portal::auth::JOB_TIMEOUT)
                .catch_panic()
                .enable_tracing()
                .build($handler)
        })
    }};
}

pub(crate) use mail_worker;

/// Registers the four mail workers (J01, J12).
pub(crate) fn register_mail_workers(
    monitor: Monitor,
    queues: &MailQueues,
    service: &PortalMailService,
) -> Monitor {
    let monitor = mail_worker!(
        monitor,
        queues,
        service,
        confirmation,
        CONFIRMATION_MAIL_QUEUE,
        confirmation_mail
    );
    let monitor = mail_worker!(
        monitor,
        queues,
        service,
        account_exists,
        ACCOUNT_EXISTS_MAIL_QUEUE,
        account_exists_mail
    );
    let monitor = mail_worker!(
        monitor,
        queues,
        service,
        reset,
        RESET_MAIL_QUEUE,
        reset_mail
    );
    mail_worker!(
        monitor,
        queues,
        service,
        password_changed,
        PASSWORD_CHANGED_MAIL_QUEUE,
        password_changed_mail
    )
}

/// Where a refused mail waits: its queue, the refusals before this run, and its next payload.
pub(crate) struct Retry<J> {
    pub queue: &'static str,
    pub tries: u8,
    pub next: J,
}

/// Ends a run. A refused mail goes back to the outbox with a longer pause each time, then to the
/// dead set; the send released its claim (J03). A permanent failure goes there at once. A database
/// error keeps the retry of the queue (J05). A link mail that waits past the end of its link finds
/// no row and stops.
pub(crate) async fn settle<J: Serialize>(
    service: &PortalMailService,
    attempt: &Attempt,
    sent: Result<(), MailJobError>,
    retry: Retry<J>,
) -> Result<(), BoxDynError> {
    let Err(error) = sent else {
        return Ok(());
    };
    match error {
        MailJobError::Invalid | MailJobError::Link => Err(permanent(error)),
        MailJobError::Database(_) => Err(give_up_after(attempt, error.into())),
        MailJobError::Refused => {
            let Some(pause) = RETRY_PAUSES.get(usize::from(retry.tries)) else {
                return Err(permanent(error));
            };
            let Retry { queue, tries, next } = retry;
            service
                .send_later(queue, &next, *pause)
                .await
                .map_err(|later| give_up_after(attempt, later.into()))?;
            tracing::warn!(queue, tries, "a mail was refused; it is tried again later");
            Ok(())
        }
    }
}

async fn confirmation_mail(
    job: ConfirmationMailJob,
    service: Data<PortalMailService>,
    attempt: Attempt,
) -> Result<(), BoxDynError> {
    let sent = service
        .send_confirmation(job.registration_id, job.mail_id)
        .await;
    let retry = Retry {
        queue: CONFIRMATION_MAIL_QUEUE,
        tries: job.tries,
        next: ConfirmationMailJob {
            tries: job.tries.saturating_add(1),
            ..job
        },
    };
    settle(&service, &attempt, sent, retry).await
}

async fn account_exists_mail(
    job: AccountExistsMailJob,
    service: Data<PortalMailService>,
    attempt: Attempt,
) -> Result<(), BoxDynError> {
    let sent = service
        .send_account_exists(job.account_id, job.mail_id)
        .await;
    let retry = Retry {
        queue: ACCOUNT_EXISTS_MAIL_QUEUE,
        tries: job.tries,
        next: AccountExistsMailJob {
            tries: job.tries.saturating_add(1),
            ..job
        },
    };
    settle(&service, &attempt, sent, retry).await
}

async fn reset_mail(
    job: ResetMailJob,
    service: Data<PortalMailService>,
    attempt: Attempt,
) -> Result<(), BoxDynError> {
    let sent = service.send_reset(job.reset_id, job.mail_id).await;
    let retry = Retry {
        queue: RESET_MAIL_QUEUE,
        tries: job.tries,
        next: ResetMailJob {
            tries: job.tries.saturating_add(1),
            ..job
        },
    };
    settle(&service, &attempt, sent, retry).await
}

async fn password_changed_mail(
    job: PasswordChangedMailJob,
    service: Data<PortalMailService>,
    attempt: Attempt,
) -> Result<(), BoxDynError> {
    let sent = service
        .send_password_changed(job.account_id, job.mail_id)
        .await;
    let retry = Retry {
        queue: PASSWORD_CHANGED_MAIL_QUEUE,
        tries: job.tries,
        next: PasswordChangedMailJob {
            tries: job.tries.saturating_add(1),
            ..job
        },
    };
    settle(&service, &attempt, sent, retry).await
}

#[cfg(test)]
mod tests;
