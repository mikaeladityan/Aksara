# Rules J — Background Jobs

Stack: Redis + `apalis` 1.0 (`apalis-redis`, `apalis-cron`), the Rust counterpart of BullMQ.
How-to: `../../../backend-jobs/SKILL.md`.

## J01 — Jobs run in the worker process

`bin/worker.rs` runs every job handler and every cron schedule. The API process only enqueues.
A slow import or a crash in a handler then never affects request latency, and the worker
scales independently. Both binaries use the same library, services, and `AppState`.

## J02 — Outbox for jobs caused by a DB change

Redis and Postgres do not share a transaction. Two failure modes follow:
- enqueue **before** commit → the job runs, then the transaction rolls back: the job acts on data that does not exist;
- enqueue **after** commit → the process dies between commit and enqueue: the job is lost.

So a service that changes data and needs a job inserts an `outbox_jobs` row **in the same
transaction**. The outbox relay (a cron job in the worker) pushes pending rows to Redis with
the outbox id as idempotency key and marks them sent. Direct enqueue (`JobQueue::enqueue`)
is allowed only when no DB change must stay consistent with the job, for example "resend
this email" on an existing record.

## J03 — Idempotent handlers

The queue delivers at least once: a worker can crash after doing the work but before
acknowledging it, and the relay can push twice. A handler must give the same result when
it runs twice:
- check state first ("already sent?", "status already `done`?"), or
- rely on a unique constraint and treat the violation as success, or
- use a natural idempotency key (`TaskBuilder::idempotency_key`).

## J04 — Small payloads

```rust
// ❌ a snapshot that is stale by the time the job runs
struct SendInvoice { invoice: InvoiceDto }
// ✅ the handler reads the current state
struct SendInvoice { invoice_id: Uuid }
```

Payloads are JSON in Redis. Never put secrets, tokens, or file contents in them. Files go to
object storage; the payload carries the storage key.

## J05 — Explicit retries

Redis owns the retry: apalis-redis re-schedules a failed task by itself. Do not add apalis
`.retry(..)` layers on top; the two retry loops would multiply. Every handler maps its error
through `platform::jobs::give_up_after`, which makes the error permanent at `MAX_ATTEMPTS`.
Errors that will never succeed on retry (record not found, validation failure, business rule
violation) are wrapped in `AbortError` (`permanent`), so the task goes straight to the dead set.
Transient errors (DB timeout, network) are returned as-is.

## J06 — Thin handlers

```rust
async fn handle(job: SendInvoice, svc: Data<InvoiceService>) -> Result<(), BoxDynError> {
    svc.send(job.invoice_id).await.map_err(classify)
}
```

The logic lives in a service method, so it is tested with `#[sqlx::test]` like any other
service method (T01). The handler only decodes, calls, and classifies the error (J05).

## J07 — Queue naming

`<module>.<job>` in snake_case: `invoices.send_email`, `event_packages.import`. One payload type per
queue. The owning module defines the payload and handler in `modules/<feature>/jobs.rs`.
Other modules enqueue only through the owner's service (A02).

## J08 — Redis for queues

- `maxmemory-policy noeviction`: under memory pressure, any other policy deletes queue keys
  and jobs disappear silently.
- `appendonly yes` with `appendfsync everysec`: a restart keeps the queue.
- A cache needs an eviction policy (`allkeys-lru`) and a queue must have none, and the policy is
  per instance, so cache and queue use **separate Redis instances**.

## J09 — One scheduler

If every worker replica runs the cron schedules, each tick runs N times. Exactly one
instance has `WORKER_RUN_SCHEDULES=true`. Scheduled handlers are still idempotent (J03),
because a restart near a tick can repeat it.

## J10 — User-visible state in Postgres

Import progress, export results, and job status that the UI shows live in a Postgres table
owned by the module (`imports`, `exports`). Redis job state is operational and short-lived;
keep `persist_results` on (it controls the ack) and vacuum finished jobs on a schedule.

## J11 — A dead run ends

**Why.** A worker that is killed leaves `status = 'running'`. The index that allows one running import per
Tenant then blocks every later import, and nobody can fix it from the screen.

A schedule sets `failed` on each run in `pending` or `running` whose `updated_at` is older than the limit
(default 15 minutes). Every chunk updates `updated_at`, and its `UPDATE` has `WHERE status = 'running'`. No row
means that the run was ended: the job stops with `AbortError`. Example: `import-pipeline`.

## J12 — Timeout and panic of a job

A job without a timeout that waits for a dead peer holds one place of the concurrency limit until a restart. Set `.timeout(..)` well
above the normal time, and `.catch_panic()` so that a panic is a failed try of that job.
