# Testing Playbooks

This index selects a verification recipe by the layer of the change. The TDD scope follows
[`docs/conventions/testing-policy.md`](../conventions/testing-policy.md). These playbooks do not
add a component-test duty for presentation changes.

## Selection matrix

| Change | Must verify | Playbook / skill |
|---|---|---|
| Migration, query, transaction | Up and down migration, constraints, `.sqlx` cache, query plan for hot queries | `backend-database`; `cargo sqlx prepare --workspace --check -- --all-targets --all-features` |
| Backend service / repository | RED → GREEN → REFACTOR, every error variant, audit entry (T01, S02) | `backend-testing` |
| Backend endpoint | Status codes, `ErrorBody`, auth 401/403, validation 422, contract diff | [API integration](./api-integration.md); `backend-testing` |
| API contract | `openapi.json` diff shows only the intended change; frontend type check passes | `backend-verify` steps 6–7 |
| Background job | Enqueue through the outbox, idempotent handler, retry and permanent failure | `backend-jobs`; `backend-testing` |
| Money, quota, or status change | Parallel calls keep the invariant (T07); idempotency key replay (T08); Tenant isolation (T10); abuse cases (T11) | [API integration](./api-integration.md); `backend-testing` |
| List or detail query | Same statement count for 1 and 20 rows (T09, D09) | [API integration](./api-integration.md); `backend-testing` |
| Integrity under real HTTP concurrency | k6 Tier 1: checks and counters, no latency thresholds (T12). Ask first | [k6](./k6.md) |
| Latency and throughput | k6 Tier 2 on the VPS or staging only, release build (T12). Ask first | [k6](./k6.md) |
| Frontend API function, load, action, schema | Request mapping, error mapping, 401/403, 422 → field errors, URL fallbacks | `frontend-testing` |
| Presentational UI | Browser or visual check, responsive, focus, required states | [Browser / UI](./browser-ui.md); `frontend-ui` |
| Critical end-to-end flow | Playwright; ask first only when E2E writes to a database without `_uat_` | [Browser / UI](./browser-ui.md) → Browser runs |
| CI pipeline | Same gates as `backend-verify` and `frontend-verify` on a runner | [CI](./ci.md) |

## Evidence minimum

Record the full command, the working directory, a fresh run or a cache hit, the fixtures and
services used, and the risks that stay unverified. For UI, record the route, the account and
permissions, the viewports, the states checked, and a screenshot or the reason a browser was
not available. A successful build alone does not prove visual correctness.

## Command index

```bash
# services for backend tests (host Postgres + Redis, no Docker)
pg_isready && redis-cli ping

# backend (repo root)
cargo test -p core-api <module>::                  # affected module
cargo test -p core-api --test it <feature>::       # one HTTP test module (all modules share the `it` binary)
cargo test --workspace                        # full suite (backend-verify)

# contract
bun turbo run openapi --filter=core-api
bun turbo run build --filter=@aksara/api-client

# frontend (repo root)
bun run --cwd apps/admin-web test src/lib/features/<feature>   # affected feature; needs Chromium once
bun run --cwd apps/admin-web check

# k6 (not installed yet; ask before every run, T12)
k6 version
k6 run tests/k6/correctness/<scenario>.ts -e K6_BASE_URL=http://127.0.0.1:3100   # dev: integrity only
k6 run tests/k6/perf/<scenario>.ts -e K6_BASE_URL=<staging-url>                   # VPS or staging only
```

Run the commands that match the layer. Never delete a test or lower a gate to make a suite
green (T05, FQ05).
