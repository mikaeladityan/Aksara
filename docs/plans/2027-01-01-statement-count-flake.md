# Plan: a flaky statement count test turned main red

Date: 2027-01-01 · Branch: `bugfix/statement-count-flake` (flow §2.0) · Tier: Bug · Job: bugfix
Modules: [lembaga](../modules/lembaga/README.md)

## Brief

- Goal: CI of `main` failed on `ff533f0` in a test that passed on the same code in the pull request.
- Expected result: the four T09 tests of the Lembaga routes give the same count at every run.
- Non-goals: product code, other tests, and a retry of a failed test.

## Design

- Symptom: `each_member_route_runs_the_same_statements_for_1_and_20_members` got `[8, 14, 14, 14]` and `[8, 12, 14, 15]` (CI run 53046589353).
- Trigger: the pool of the app opens a new connection inside a counted request. Its set-up statements count. Locally 1 of 32 rounds failed under CPU load.
- Root cause: `TestApp::new` has a pool with several connections (`apps/core-api/tests/it/tenant_members.rs:833`, `apps/core-api/tests/it/tenant_close.rs:524`). The fix of L016 changed the
  profile and the invitation tests only. Nobody looked for the same pattern in the two other files.
- Fix: both tests use `TestApp::with_one_connection`. A helper in `apps/core-api/tests/it/common/` counts the statements and first asserts that the app has one connection. All four files
  use it, so a test with the wrong app fails at every run, not now and then.
- Expected result, source: rule T09 and lesson L016.

Coverage: C8 Clear (T09, L016), C11 N/A (no contract change), C13 Clear (T1); every other category N/A: only test code changes

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Verification | Depends |
|---|---|---|---|---|---|---|
| T1 | be | tests | `apps/core-api/tests/it/common/`, `apps/core-api/tests/it/tenant_members.rs`, `apps/core-api/tests/it/tenant_close.rs`, `apps/core-api/tests/it/tenant_profile.rs`, `apps/core-api/tests/it/tenant_invitations.rs` | `backend-testing` | `cargo test -p core-api --test it the_same_statements_for`: with the helper alone, the two tests on `TestApp::new` fail at every run; then all four pass, also in 60 seconds of rounds under CPU load | – |
| T2 | be | docs | `docs/lessons/L016-count-statements-on-one-connection.md`, `.agents/skills/backend-testing/references/integrity.md` | `lessons-learned` | `bun run check:lessons`; `bun run check:refs` | T1 |

## Execution Context

- Plan approved: user, 2027-01-01 (Plan stop, flow §5)
- Execution mode: 1 (after the Plan stop; flow §5)
- Session environment: Env: local-dev · Harness: orca 1.4.329 · Session: claude:opus-5.6
- Main executor: claude:sonnet
- Code reviewer: codex:gpt-6-luna high
- Review cap: 5
- Finish: push + PR + CI check + merge (user, 2027-01-01)

## Record

Bug: CI of `main` failed in a statement count test that passed on the same code in the pull request.
Root cause: the pool of the app opened a new connection inside a counted request — evidence: CI run 53046589353, and 1 of 32 local rounds under CPU load.
Fix: `count_statements` refuses an app with more than one connection, and the two tests use one connection (`d6edf3f`).
Test: with the helper alone, the tests of the members and the close failed at every run. Then all four passed, also in 60 seconds of rounds under CPU load.
Verification: `backend-verify` on `d6edf3f`: fmt, clippy, `cargo test --workspace`, rules, sqlx check: exit 0.
Security: no product code changes, so no finding.
Review: `docs/reviews/2027-01-01-statement-count-flake-code.md`
Related risks: three older tests count on the plain test pool: `portal/auth/tests.rs:145`, `admin/auth/authenticate.rs:381`, and `admin/auth/repository.rs:635`, all below
`apps/core-api/src/modules/`. That pool runs no `SET ROLE`, and none of them has failed. They are outside this plan: a follow-up.

UAT: n/a — only test code changes

Lessons: L016, with the return of the mistake and its new guard
