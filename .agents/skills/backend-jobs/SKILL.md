---
name: backend-jobs
description: 'Background jobs with Redis + apalis: worker binary, jobs.rs, transactional outbox, retries, idempotency, cron schedules, retention, long imports and exports. Use when work runs outside the request — "queue", "worker", "cron", "jalankan tiap malam", "import CSV", "export besar".'
---

# Background Jobs (Redis + apalis)

`apalis` 1.0 with the `apalis-redis` backend plays the role BullMQ plays in Node:
typed jobs, retries, delays, idempotency keys, priorities, cron via `apalis-cron`,
graceful shutdown, and an optional web board. Rules: J01–J12
(`../backend-dev-flow/references/rules/jobs.md`).

| Reference | Read when |
|---|---|
| `references/setup.md` | First job in the project; `bin/worker.rs`, `crates/platform/src/jobs.rs`, Redis config, dependencies |
| `references/module-jobs.md` | Adding a job to a module (payload, handler, registration, enqueue) |
| `references/outbox.md` | A DB change must trigger a job (most cases) |
| `references/schedules.md` | Cron jobs, retention/maintenance jobs, the outbox relay schedule |
| `references/long-running.md` | Imports, large exports, anything with progress or chunks |

## Decide: request, direct enqueue, or outbox?

```
Must the work finish before the response?          → do it in the request (service call)
Is it triggered by a DB change in this request?     → outbox row in the same transaction (J02)
No DB change to stay consistent with?               → JobQueue::enqueue after the work (direct)
Does it run on a timetable?                         → schedule in the worker (J09)
```

## Add a job — steps

1. **Service method first.** Put the work in a `pub` method of the owning module's service,
   written to be idempotent (J03). Test it with `#[sqlx::test]` (T01).
2. **Payload + handler** in `modules/<feature>/jobs.rs`: payload with ids only (J04), handler
   that calls the service method and classifies the error (J05, J06).
3. **Register** the worker in the module's `register_workers` and list it in `src/jobs.rs`.
4. **Enqueue** through the outbox (J02) or `JobQueue::enqueue`, from a service method — never
   from a handler.
5. **Security:** the handler re-validates anything it trusts from the payload; no secrets in payloads.
6. **Verify:** `backend-verify`, plus run the worker locally against Redis and watch one job
   finish (`bun run --cwd apps/core-api worker`, started in the background and stopped after the
   check: the worker is a long-running process and blocks a foreground call until the timeout).

## Checklist

- [ ] Queue name `<module>.<job>`; one payload type per queue (J07).
- [ ] Payload carries ids, not snapshots, secrets, or file contents (J04).
- [ ] Handler is thin and idempotent; running it twice is safe (J03, J06).
- [ ] Permanent failures → `AbortError`; transient errors retried by apalis-redis up to `give_up_after`, no `.retry(..)` layer (J05).
- [ ] Jobs from DB changes go through the outbox (J02).
- [ ] User-visible progress/results stored in Postgres (J10).
- [ ] Production Redis: `noeviction`, AOF, a dedicated queue instance (J08).
- [ ] Cron schedules only run where `WORKER_RUN_SCHEDULES=true` (J09).
- [ ] Concurrency set deliberately per worker (DB pool size and external rate limits).

## Version note

The references may be ahead of the compiled code. Status per file: `references/setup.md` →
"Compiled status". Keep every direct `apalis` call inside `crates/platform/src/jobs.rs` and the `jobs.rs`
files, so a correction touches few places.

