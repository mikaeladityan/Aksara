# Process Wiring — `lib.rs`, `main.rs`, `bin/`, `config.rs`

The scaffold exists. Read the real file before you change it; this page holds only the decisions
that the code does not explain. Router composition and `AppState` are in `app-and-state.md`.

`apps/core-api` is a **library plus binaries**. The library holds everything, so every process and
the integration tests use the same code. `crates/platform` holds the code that knows no business
module; a later service (`apps/exam-api`) reuses it.

| File | Owns |
|---|---|
| `apps/core-api/src/main.rs` | Starts the HTTP server. Bootstrap only |
| `apps/core-api/src/app.rs`, `apps/core-api/src/state.rs` | Router, global layers, service wiring |
| `apps/core-api/src/config.rs` | `Config::from_env` and `Config::for_tests` |
| `apps/core-api/src/permission.rs` | The permission registry and the app's `Actor` alias |
| `apps/core-api/src/jobs.rs`, `apps/core-api/src/schedules.rs` | Worker wiring and cron schedules (`backend-jobs`) |
| `apps/core-api/src/bin/worker.rs` | Background jobs process |
| `apps/core-api/src/bin/migrate.rs` | Applies the embedded migrations; a deploy needs no `sqlx-cli` |
| `apps/core-api/src/bin/openapi.rs` | Writes `openapi.json`. Needs no database |
| `apps/core-api/src/bin/create_admin.rs` | Creates the first Super Admin. Reads the password from the terminal |
| `apps/core-api/src/bin/uat_seed_admin.rs` | Seeds a UAT admin. Refuses a database that is not local and `_uat_` |
| `apps/core-api/build.rs` | Reruns the build when `migrations/` changes |
| `crates/platform/src/shutdown.rs` | One shutdown signal for the API and the worker |

Rules:

- `sqlx::migrate!` and `#[sqlx::test]` embed the migrations at compile time. The compiler watches
  only the files that already existed; `build.rs` closes that gap. Never delete it.
- `Config::from_env` requires every API variable. Never make a variable optional only because one
  binary does not need it: give that binary its own read.
- A secret in `Config` is a `SecretString`, so `Debug` never prints it (S03).
- `Config::for_tests` reads `REDIS_TEST_URL` and never the development index.
- A new variable goes into `Config`, the root `.env.example`, and the env block of
  `.github/workflows/ci.yml` in one commit. `bun scripts/check-ci-env.ts` checks the last one.
