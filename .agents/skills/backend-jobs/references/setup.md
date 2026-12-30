# Setup — Dependencies, Redis, Worker Binary, `crates/platform/src/jobs.rs`

## Dependencies (root `Cargo.toml`)

```toml
[workspace.dependencies]
apalis = { version = "1", features = ["retry", "tracing", "timeout", "limit", "catch-panic"] }
apalis-redis = "1"
apalis-cron = { version = "1.2", default-features = false, features = ["jiff"] }  # jiff: chrono is unmaintained
jiff-cron = "0.3"            # TimeZone::UTC; apalis-cron does not re-export it
redis = { version = "1.7", features = ["tokio-comp", "connection-manager"] }
```

Add the same names with `.workspace = true` to `apps/core-api/Cargo.toml`. `apalis-redis` already
depends on `redis` 1.7; keeping our `redis` on 1.7 avoids two versions in the build.

## Redis (J08)

Local development uses the host Redis from Homebrew, index 8 (`AGENTS.md` → Local setup). No
Docker. That instance is shared and has no AOF, so it does not prove J08.

Never `FLUSHDB` index 8 while the worker runs; stop the worker first, or restart it after.
apalis-redis keeps each worker in the `<queue>:workers` sorted set; a flush removes it, and the
next poll fails with `Cant fetch next: worker not registered`. `supervise` restarts the worker
under a new name and spends one restart of its budget. Six flushes in one minute end the process.
One `restarting worker` line after a flush is not a bug.

Production queue instance (`redis.conf`):

```conf
appendonly yes
appendfsync everysec
maxmemory-policy noeviction
```

If the app later needs a cache, add a second instance with `allkeys-lru`. Never point the cache
and the queue at the same production instance.

## Where the code lives

| File | Owns |
|---|---|
| `crates/platform/src/jobs.rs` | The only producer API that modules use |
| `crates/platform/src/worker.rs` | `supervised_run` and the restart budget |
| `apps/core-api/src/jobs.rs` | Registers every worker of this app |
| `apps/core-api/src/schedules.rs` | The list of cron schedules |
| `apps/core-api/src/bin/worker.rs` | The process |

`WORKER_RUN_SCHEDULES=true` on exactly one worker instance (J09). `crates/platform/src/shutdown.rs`
gives the API and the worker the same shutdown signal.

Always run the monitor through `supervised_run`. apalis 1.0 restarts no worker by
default: one failed backend fetch ends the worker, and the process stays up with no consumer.
`supervise` sets `Monitor::should_restart`. It restarts on `WorkerError::BackendError` up to
`MAX_WORKER_RESTARTS` per `RESTART_WINDOW`. Past that budget it notifies `supervised_run`.
A missed cron tick (`apalis_cron::Error::OutOfRange`) restarts outside the budget: a busy host
polls late, and the restart computes the next tick.
The failure then starts the same shutdown as SIGTERM, so `SHUTDOWN_TIMEOUT` bounds it, and the
process exits non-zero. Do not call `ctx.shutdown()` from the callback: it skips the terminator,
and a busy worker can hold the process open. Read the failure from a shared
flag after the run: the monitor drops the signal future when its last worker ends first. Do not use `worker.restarts()` as the budget: it
never resets. The code and its tests live in
`crates/platform/src/worker.rs`.

Deploy the API and the worker as two processes from the same build. Keep every direct `apalis`
call inside `crates/platform/src/jobs.rs`, `crates/platform/src/worker.rs`, and the `jobs.rs` files, so
an upgrade touches few places.
