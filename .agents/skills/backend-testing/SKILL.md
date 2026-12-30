---
name: backend-testing
description: 'Write, fix, and run backend tests: unit, #[sqlx::test] on real Postgres, HTTP tests through the router, fakes, and integrity tests (races, idempotency, N+1, Tenant isolation, abuse). Use for any backend behavior change or bug (failing test first), red or flaky tests, "test gagal", "add tests".'
---

# Backend Testing

Tests prove real behavior: real SQL, real routing, real serialization, real auth. The
database is never mocked (T04). Rules: T01–T12 (`../backend-dev-flow/references/rules.md`; detail
for T01–T12 in `rules/testing.md`).

| Reference | Read when |
|---|---|
| `references/http-helpers.md` | Writing integration tests (`TestApp`, tokens, request builders) |
| `docs/testing/api-integration.md` | The request matrix every endpoint test set must cover |
| `references/integrity.md` | Races, idempotency, statement count, two-Tenant fixture, abuse cases (T07–T11) |
| `references/external-io.md` | The code calls email, payment, storage, or another external API |
| `docs/testing/k6.md` | k6 correctness or performance scenarios (T12) |
| `../backend-module/templates/06-tests.md` | You want a complete example for one module |

## Three layers

| Layer | Location | Proves | DB |
|---|---|---|---|
| Unit | `#[cfg(test)] mod tests` in the same file | Pure logic: state transitions, price math, parsing | No |
| Module | `src/modules/<feature>/tests.rs` | Service + repository + constraints + audit, every error variant | `#[sqlx::test]` |
| HTTP | `apps/core-api/tests/it/<feature>_http.rs`, added as `mod <feature>_http;` in `tests/it/main.rs` (one test binary) | Routing, extractors, validation, auth (401/403), status codes, error JSON | `#[sqlx::test]` |

The HTTP layer and the worker job tests run as the runtime role `aksara_app` (S17). Build the
app or the job on `runtime_role_pool(&pool)`. Seed and assert with the owner `pool`. A new table
needs its grant for the runtime role, or these tests fail. Never run `SELECT ... FOR UPDATE` or
`FOR SHARE` on a table with no UPDATE grant: use an advisory lock.

Most tests belong to the **module** layer. HTTP tests cover each endpoint's success, auth,
and main error status; the logic itself is already covered below.

## What to write

| Change | Tests |
|---|---|
| New service method | Success + each `XxxError` variant + audit row for mutations (T01) |
| New endpoint | Success, 401, 403 (non-system token; none for an authenticated-only endpoint, which tests own-row scope instead), main 4xx (T02) |
| Branching logic with no IO | Unit tests, including edge values (0, negative, max, empty) |
| Soft-delete table | Hidden from reads, unique value reusable, retention move/purge (`backend-database` → soft-delete.md) |
| Bug fix | A test that fails for the bug **first**, then the fix (T03) |
| Money, quota, or status change | N ≥ 10 parallel calls, one invariant check (T07) |
| POST that needs an `Idempotency-Key` (S11) | Replay, reused key with another body, parallel calls with one key (T08) |
| List or detail method | Same statement count for 1 and 20 rows (T09) |
| List that joins a batch read (names, labels) | One key on two rows: both rows carry the value; read the map with `get`, never `remove` |
| Tenant-owned data | Tenant B actor: 404 on detail, update, delete; absent from list (T10) |
| Module with an Abuse cases table | One test per row (T11) |
| Service count that a commit trigger repeats (D13) | A direct test of the count; the trigger hides a wrong count |

## `#[sqlx::test]`

```rust
#[sqlx::test]
async fn cancel_paid_order_is_rejected(pool: PgPool) {
    let svc = OrderService::new(pool.clone(), EventPackageService::new(pool));
    // ...
}
```

- Each test gets a **new, isolated database** with all migrations from `apps/core-api/migrations/`.
  Tests run in parallel and never see each other's data.
- Needs `DATABASE_URL` pointing to a server where the user may `CREATE DATABASE`.
- HTTP tests also need Redis, because `AppState` holds a Redis connection. Tests read
  `REDIS_TEST_URL` (default index 2), never `REDIS_URL` (index 1 is development data).
  Job handlers are tested through their service methods; see `../backend-jobs/references/module-jobs.md`.
- Shared reference data: `#[sqlx::test(fixtures("regions"))]` loads `fixtures/regions.sql`
  next to the test file. Data for one test is created inside that test, through the service.
- Use `Actor::system()` in service tests; permission behavior is tested at the HTTP layer with
  `app.admin_token(email, false, &[key])`, a real session of a non-system actor (`backend-auth` checklist C).
  Exception: Tenant isolation (T10) needs one Tenant actor per Tenant.
- After DDL that changes a column in a `#[sqlx::test]`, close the pool and open a new one; old connections hold stale plans (`0A000`).

## Integrity tests (T07–T11)

Full code: `references/integrity.md`. Write these at the service level. An HTTP test that needs an
actor uses `app.admin_token(..)`: it inserts a real session and issues a real token.

### T07 — Concurrency

- Run N ≥ 10 calls at the same time with `futures::future::join_all`. Never use sequential calls.
- Assert the invariant from the database: exactly one success, no oversell, final balance.
- Assert the exact error variant of every failed call (`InvalidState`, `InsufficientQuota`).
- The `#[sqlx::test]` pool has 5 connections. For more overlap, take
  `(PgPoolOptions, PgConnectOptions)` and set `max_connections(10)`. Never go above 20.
- Do not use `tokio::spawn`. The test runtime is current-thread; `join_all` overlaps the IO.
- Write one race test per guarded write path (create, activate) and per parent kind. One path
  never covers another.
- Wrap the join of a race test in a timeout, and assert the full set of allowed outcomes.

### T08 — Idempotency

- Same key, same body twice: the same response (compare as JSON) and one side effect.
- Same key, other body: `IdempotencyKeyReused` (422 `idempotency_key_reused`), no new effect.
- Ten parallel calls with one key: one effect; every success returns the same response.
- Count every side effect: the row, quota movements, outbox rows, audit rows.
- An S11 exception route (no header, `rules/security.md` → S11 exceptions): a replay and ten
  parallel calls give one state change and one mail (outbox row). Assert the guard's error on the replay.

### T09 — Statement count (N+1 guard)

- Wrap the call in `count_queries`. It counts the tracing events of target `sqlx::query`,
  one per statement, for that future only.
- Warm up once, measure with 1 row, seed 19 more, measure again. Assert the same count.
- Warm up and measure on one connection (`one_connection_pool`); a cold connection adds enum type lookups.
- A higher count for 20 rows is an N+1 (D09). Fix the query; never change the assertion.

### T10 — Tenant isolation

- Load `tests/fixtures/two_tenants.sql` (create it from `references/integrity.md` → two-Tenant
  fixture when the file does not exist yet). Create the record as a Tenant A actor.
- As a Tenant B actor: detail, update, and delete return `NotFound`; the list omits the record.
- Never use `Actor::system()` here. It has no Tenant and bypasses permissions.
- Prove a cross-Tenant 404 test red by breaking the Tenant filter. A removed route also answers
  404.

### T11 — Abuse cases

- One test per row of `docs/modules/<module>/README.md` → Abuse cases. Put the test name in the row.
- Cover at least: a tampered price or total, a negative or overflowing amount, a refund above
  the paid amount, an edit of a posted record, and a replayed webhook.
- Assert that the state did not change, not only the error.

### T12 — k6

k6 runs only when the user says yes. Tier 1 checks correctness in dev, without latency
thresholds. Tier 2 measures latency on the VPS or staging only. Rust tests stay the primary
guard. Read `docs/testing/k6.md`.

## Style (T06)

- Name = behavior sentence: `cancel_paid_order_is_rejected`.
- Arrange / act / assert, separated by blank lines.
- Assert the exact variant: `matches!(err, OrderError::InvalidTransition { .. })`, not `is_err()`.
- `unwrap()` is allowed in tests (`clippy.toml`).
- No exact timestamps, no dependence on test order, no row order without `ORDER BY`.
- A test that fixes a date seeds every timestamp its CHECK compares; never leave one to `now()`.

## Run

```bash
cargo test --workspace                      # everything: only in backend-verify (branch-finish)
cargo test -p core-api event_packages::                # one module's tests
cargo test -p core-api --test it event_packages_http::      # one integration module
cargo test -p core-api -- --nocapture            # show tracing output
cargo test -p core-api -- admin::auth:: platform::  # two filters: both after `--` (libtest ORs them). Before `--` only one filter fits
RUSTC_BOOTSTRAP=1 cargo test -p core-api --lib -- -Z unstable-options --report-time   # slow suite: time per test first
```

Run the module's tests while you work and as the task `Verification`. Use the `<module>::`
filter. Add the `<module>_http::` integration filter when an endpoint changed. The full suite
runs once, in `backend-verify` at `branch-finish` or O7. Never run it per task or per commit.
The one exception is in `docs/conventions/testing-policy.md` → Bounded: invalid evidence.
If Postgres is down, `#[sqlx::test]` fails to connect. Start it and run again. Never skip,
`#[ignore]`, or weaken a test to get green (T05).
