# API Integration Verification

Use full-flow HTTP tests through the Axum router to prove that routing, extractors,
authentication, validation, the service, the database, and error rendering work together. The
helpers (`TestApp`, tokens, request builders) are in `apps/core-api/tests/it/common/mod.rs`
(`backend-testing/references/http-helpers.md`).

## Environment and reset

```bash
pg_isready && redis-cli ping     # host services (AGENTS.md → Local setup)
cargo test -p core-api --test it <feature>_http::
```

- `#[sqlx::test]` gives each test its own fresh database and runs the migrations (T04). No
  manual reset, no shared rows between tests (T06).
- Shared reference data goes in fixtures: `#[sqlx::test(fixtures("regions"))]`.
- Do not replace Postgres or the queue Redis with a mock for service or integration tests.
  External IO (email, Sheets, payment) uses the fakes from `backend-testing`.
- If a sandbox blocks localhost connections, rerun the same command with host access and record
  both results.

## Request matrix

| Case | Minimum assertion |
|---|---|
| Happy path | Explicit status (200 / 201 / 204), body matches the DTO, audit entry written for a mutation |
| Malformed input | 400 `bad_request` (bad JSON, unknown field, bad path or query type) |
| Field validation | 422 `validation_failed` with `details: [{path, code, message}]`; no submitted value in the body |
| No or invalid token | 401 `unauthorized`, no side effect |
| Token without the permission (non-system) | 403 `forbidden`, no data in the body, no side effect. Not for an authenticated-only endpoint (S01 exception): it tests own-row scope (404) instead |
| Out-of-scope owner (IDOR) | 404 `not_found` (S05) |
| Missing resource | 404 `not_found` |
| Uniqueness or state conflict | 409 `conflict`, data unchanged |
| Race on a unique key | Two parallel requests: one succeeds, one returns 409 |
| Tenant isolation (T10, S09) | Actor of Tenant B: 404 `not_found` on a Tenant A record; Tenant A rows never in its list |
| Idempotency (T08, S11) | Same key + same body twice → identical status and body, one side effect; same key + other body → 422 `idempotency_key_reused`; missing key → rejected with the code that the module `api.md` names, no side effect |
| Concurrency race (T07, D12–D14) | N ≥ 10 parallel calls: exactly one success, others 409 (`invalid_state`, `stale_version`, or `conflict`); invariant holds (no oversell, final balance) |
| Server-computed fields (S10) | A body with `price`, `total`, `status`, `tenant_id`, or `created_by` → 400 `bad_request` (`deny_unknown_fields`); stored values come from the server |
| Statement count (T09, D09) | List and detail: the same statement count for 1 row and for 20 rows |
| Abuse case (T11) | One test per row of the module's Abuse cases table, with the expected result from that row |
| Job side effect | Job caused by a DB change: outbox row in the same transaction, no direct Redis push. No DB change: direct enqueue through `JobQueue` is allowed (J02) |

Use `app.admin_token(email, false, &[Permission::X.key()])` for permission cases. A system token passes every check, so it
can never prove a 403 and must not be used for the happy path of a permission test.

## Integrity tests

The `backend-testing` skill owns the helpers. This section gives the shape of each test.

- **Races (T07).** Clone the pool, build N futures that call the service or the router, and run
  them with `futures::future::join_all`. Count the results by status. Then read the database and
  assert the invariant. Never prove a race with sequential calls.
- **Idempotency (T08).** Send the same `Idempotency-Key` twice. Compare the status and the body.
  Count the side effect rows (payment, quota movement, outbox job). Repeat the parallel form with
  one key.
- **Statement count (T09).** Wrap the call in the `count_queries` helper. It counts the tracing
  events of target `sqlx::query`, which sqlx 0.9 emits once per statement. Seed 1 row, then 20
  rows, and assert the same count. The helper must enable that target at the statement log
  level [Likely: DEBUG by default].
- **Tenant isolation (T10).** Use a fixture with two Tenants. Create the record as Tenant A.
  Call detail, update, delete, and list as Tenant B.
- **Actors in HTTP tests.** An Internal Admin actor comes from `TestApp::admin_token(..)`
  (`backend-testing` → `references/http-helpers.md`). A Portal actor does not exist yet: Portal
  sign-in is not built (`docs/prd/portal.md`), so a `/portal/*` HTTP test that needs an actor
  stays at the service layer until then.
- **k6.** A k6 Tier 1 scenario repeats a race over real HTTP connections. It adds to T07 and
  T08; it never replaces them ([k6](./k6.md)).

## Contract and evidence

- Assert the HTTP status and the `ErrorBody.code`, not only the message.
- After the tests pass, regenerate the contract (`bun turbo run openapi --filter=core-api`) and check
  that the `openapi.json` diff shows only the intended change (H07).
- Record the command, the test file, the services used, a fresh or cached result, and the
  diagnosis of each failure.

## Focused commands

```bash
cargo test -p core-api --test it <feature>_http::                    # one HTTP test module (all modules share the `it` binary)
cargo test -p core-api --test it <feature>_http::<test_name>         # one test
cargo test -p core-api modules::<feature>::                     # module tests
```
