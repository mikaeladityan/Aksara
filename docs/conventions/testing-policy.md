# Testing Policy

This policy sets the TDD scope for this repository. It takes precedence over generic skill
instructions that require a test for every production change. `AGENTS.md` → "Testing policy" is
the short form. The how-to lives in `backend-testing` and `frontend-testing`.

## Scope

| Scope | Required approach |
| --- | --- |
| Backend services, repositories, endpoints, bug fixes | RED → GREEN → REFACTOR. `#[sqlx::test]` against real Postgres (T04); HTTP tests with success, 401, 403 (only where a permission is checked), and the main 4xx (T02) |
| Backend jobs | Handler idempotency, retry and failure paths, outbox write in the same transaction (J-rules, `backend-jobs`). The job code runs as `aksara_app` (see below) |
| Money, quota, or status changes | Concurrency test with N ≥ 10 parallel calls that asserts the invariant (T07). Idempotency tests for every S11 endpoint (T08) |
| List and detail queries | Statement count equal for 1 and 20 rows (T09, D09) |
| Tenant-owned endpoints and services | Tenant B gets 404 on Tenant A's record and never sees it in a list (T10, S09) |
| Modules with an Abuse cases table | One test per row (T11). The table is in `docs/modules/<module>/README.md` |
| API contract (`openapi.json`) | Regenerate and review the diff (H07). The frontend type check proves compatibility (H06) |
| Frontend feature API functions | RED → GREEN: method, path, query, body, typed result (`fakeApi`) |
| Frontend BFF handlers and form actions | RED → GREEN: success, 401 redirect, 403, 404, 422 → field errors, invalid form (FQ01, FQ04) |
| Frontend schemas and pure helpers | RED → GREEN: valid input, limits, URL fallbacks, formatter edge cases |
| Frontend presentation components | No mandatory TDD or component unit tests for colors, layout, typography, markup, labels, prop forwarding, or standard dialog and button wiring. Use visual or browser review |

The HTTP tests and the worker job tests run the code under test as the runtime role `aksara_app`,
as the API and the worker do on a server (S17). A missing grant then fails a test, not a server.
`TestApp` builds `AppState` from a runtime-role pool. The job tests pass `runtime_role_pool(&pool)` to
the job. Fixtures and assertions keep the owner pool. A service-level test that calls a service
directly keeps the owner pool.

A test written after its code needs a mutation check. Copy the file to `/tmp/<topic>/`
first. Break the code once. See the test fail. Restore the code from that copy, never with
`git checkout` (uncommitted work restores to the old version). Note the mutation in the
ledger. A test that never failed may test nothing.

Keep business decisions in the backend and data shaping in loaders, server operations, schemas, or pure helpers. Test
them there. Do not extract trivial presentation code only to create a test. Add a component test
only for a concrete behavior risk that the other layers cannot cover: permission gating, submit
and error states, keyboard flows. State that risk. No snapshot suites, no coverage quotas.

Write T07–T11 at the service layer first. The HTTP form uses `TestApp::admin_token(..)` for an
Internal Admin actor. A Portal actor does not exist until Portal sign-in is built
(`docs/prd/portal.md`), so `/portal/*` HTTP tests that need one stay at the service layer.

## k6 tiers (T12)

`docs/testing/k6.md` owns the rules: tier 1 proves integrity with no latency claim, tier 2 measures speed on a
server only, and each run needs a yes. k6 never replaces T07 and T08.

## UI verification

Inspect the affected screens and interactions: responsive layout, keyboard and focus, contrast,
and the loading, error, and empty states that the change touches. Follow
`docs/testing/browser-ui.md`. Report unavailable browser verification honestly. A successful
build does not prove visual correctness.

Run Playwright without asking, except an E2E write to a database without `_uat_` (FQ06). The UAT
phase runs after the CODE review (`docs/testing/browser-ui.md` → UAT phase).

## Existing tests and gates

Existing tests and quality gates stay in force. Do not delete tests, lower thresholds, add
`#[ignore]`, `.skip`, or `.only`, or relax a lint to get green (T05, FQ05). Update an existing
test when an intentional behavior change makes it wrong.

## Bounded execution and verification

These rules schedule local verification. They do not remove CI jobs, required reviews, or
delivery gates.

- Honor explicit user instructions to skip the spec or the plan. Load only the relevant code,
  layer skills, and references. Do not repeat completed workflow phases.
- Before you run a command, confirm its working directory, script, and environment. Backend
  tests need `DATABASE_URL` for the test database and the local queue Redis
  (host services, `AGENTS.md` → Local setup). Verify the target before any write.
- While a task runs, run only the tests of the module or feature under change. Backend: the
  module filter, plus its HTTP test module when an endpoint changed (`backend-testing` → Run).
  Frontend: the feature folder in the `server` project, and in the `browser` project when a
  component changed (`frontend-testing` → Commands). Run the full gate (`backend-verify`,
  `frontend-verify`) once on the final code, in `branch-finish` §2 or O7. Run it after the
  code and the reviews are stable. Never run the full suite per task or per commit.
- A follow-up correction reruns the affected tests and the type, lint, and build steps that its
  inputs touch. Keep the passing evidence for unchanged scopes. After the full gate ran, rerun
  a full suite only when its evidence became invalid. A failure or an environment change makes
  it invalid. Say that reason before you start it. This is the only exception to the one full
  run.
- Report an earlier full-suite result and fresh incremental results separately. Never label old
  output as a fresh pass on the final code.
- Documentation-only and skill-only changes run link and diff checks only. No application test,
  type check, or build unless tooling, configuration, or an application contract also changed.
- Before you replace a runner, confirm that it and its children have exited. Use a separate log
  per attempt. Never mix failed or interrupted output into a passing result.
- Before a long gate, state what it verifies and why its scope is necessary. When the
  authorized work and its checks pass, report completion. Do not add suites, documents, or
  review rounds to stay busy.
