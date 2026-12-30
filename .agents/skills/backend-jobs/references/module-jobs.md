# A Job Inside a Module — `modules/<feature>/jobs.rs`

Example: after an invoice is issued, email the PDF to the customer.

## 1. Service method (the real work, idempotent)

```rust
// modules/invoices/service.rs
/// Emails the invoice once. Running it again after success does nothing (J03).
/// Errors: `NotFound`; `Mail` for transient delivery failures.
pub async fn send_email(&self, invoice_id: Uuid) -> Result<(), InvoiceError> {
    let invoice = repository::find_by_id(&self.db, invoice_id)
        .await?
        .ok_or(InvoiceError::NotFound(invoice_id))?;
    if invoice.emailed_at.is_some() {
        return Ok(()); // already done by an earlier delivery of this job
    }
    self.mailer.send_invoice(&invoice).await.map_err(InvoiceError::Mail)?;
    repository::mark_emailed(&self.db, invoice_id).await?;
    Ok(())
}
```

## 2. Payload, handler, registration

```rust
// modules/invoices/jobs.rs
//! Background jobs owned by the invoices module.

use apalis::prelude::{Attempt, BoxDynError, Data, Monitor, WorkerBuilder, WorkerBuilderExt};
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;

use super::{error::InvoiceError, service::InvoiceService};
use crate::{platform::jobs::{JobQueue, give_up_after, permanent}, state::AppState};

pub(crate) const SEND_EMAIL: &str = "invoices.send_email";
const CONCURRENCY: usize = 4; // bounded by SMTP rate limits
/// The relay pushes on another connection, so no push wakes this worker. Without a poll
/// interval it fetches only on its 30 s heartbeat.
const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// A new name on every start, also on a monitor restart. apalis keys its heartbeat by worker
/// name; a reused name of a dead worker stalls the queue.
fn worker_name() -> String {
    format!("{SEND_EMAIL}:{}", Uuid::now_v7())
}

/// Payload: ids only (J04).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SendInvoiceEmail {
    pub invoice_id: Uuid,
}

/// Thin handler (J06): call the service, classify the error, cap the attempts (J05).
async fn send_email(
    job: SendInvoiceEmail,
    svc: Data<InvoiceService>,
    attempt: Attempt,
) -> Result<(), BoxDynError> {
    svc.send_email(job.invoice_id).await.map_err(|err| give_up_after(&attempt, classify(err)))
}

fn classify(err: InvoiceError) -> BoxDynError {
    match err {
        // Will never succeed on retry.
        InvoiceError::NotFound(_) => permanent(err),
        // DB or mail transport problems: Redis re-schedules the task.
        other => other.into(),
    }
}

pub(crate) fn register_workers(
    monitor: Monitor,
    state: &AppState,
    redis: &ConnectionManager,
) -> anyhow::Result<Monitor> {
    let storage = JobQueue::<SendInvoiceEmail>::new(redis.clone(), SEND_EMAIL).storage();
    let svc = state.invoices.clone();

    Ok(monitor.register(move |_restarts| {
        WorkerBuilder::new(worker_name().as_str())
            .backend(storage.clone().poll_with_interval(POLL_INTERVAL))
            .data(svc.clone())
            .concurrency(CONCURRENCY)
            .timeout(JOB_TIMEOUT)      // J12: well above the normal time
            .catch_panic()             // J12: a panic is a failed try
            .enable_tracing()
            .build(send_email)
    }))
}
```

Give each queue worker a name per start and `poll_with_interval`; prove mail latency in an
end-to-end run.

`mod.rs` declares `mod jobs;` and re-exports `pub(crate) use jobs::register_workers;`.
`src/jobs.rs` calls it (see `setup.md`).

## 3. Enqueue

From a service method, never a handler (A04):
- the job follows a DB change in the same request → outbox (`outbox.md`), the normal case;
- no DB change involved → `self.send_email_queue.enqueue(SendInvoiceEmail { invoice_id }, EnqueueOptions::default()).await`.

Another module that needs this job calls an `InvoiceService` method; it never builds the
payload itself (A02, J07).

## 4. Tests

- The service method gets normal `#[sqlx::test]` tests: success, already-sent (idempotent),
  not found (T01, J03).
- `classify` gets a unit test: `NotFound` is permanent, everything else is not.
- `give_up_after` gets a unit test in `crates/platform/src/jobs.rs`: transient before `MAX_ATTEMPTS`,
  permanent at it, and an `AbortError` stays permanent.
- The handler and registration are covered by running the worker locally once (`backend-jobs` step 6).
  An end-to-end test with real Redis is optional and lives in `tests/jobs_*.rs`. Redis is
  required for the test suite, like Postgres: tests read `REDIS_TEST_URL` (default index 9,
`config.rs`), and an unreachable Redis fails the test, never skips it (T05).
