# Plan: admin session revoke during a sign-in

Date: 2026-12-31 · Branch: `bugfix/admin-session-revoke` (flow §2.0) · Tier: Bug · Job: bugfix
Modules: [admin-auth](../modules/admin-auth/README.md), [admin-accounts](../modules/admin-accounts/README.md)

## Brief

- Goal: an action that ends the sessions of an `Account` answers 500 when a sign-in of that `Account` commits at the same time.
- Expected result: the action succeeds, and the session of that sign-in ends too.
- Non-goals: a migration, a contract change, and other uses of `now()`.

## Design

- Symptom: 500, and the whole action rolls back. A suspend leaves the `Account` active until the operator tries again.
- Trigger: the action waits for the `Account` row while a sign-in holds it and stores a new session.
- Reach: password change, password reset, MFA reset, suspend, session end by an operator. The MFA confirmation shares the statement.
- Expected result, source: admin-auth BR8, admin-accounts BR4, rule D07, lesson L008.
- Root cause: `apps/core-api/src/modules/admin/auth/repository.rs:334` and `:350` stamp `revoked_at` with `now()`, the start of the
  transaction. It is older than `created_at` of the new session, so `admin_sessions_revoked_ck` refuses the row.
- Fix: `clock_timestamp()` in `revoke_all_sessions` and `revoke_other_sessions`, as commit `15e2803` did for the Portal.
- `revoke_session` stays: its caller names a session that exists before the transaction starts.

Coverage: C4 Clear (BR8, BR4), C8 Clear (L008; reproduced: 5 of 5 actions answered 500), C11 N/A (no contract change), C13 Clear (T1)

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Verification | Depends |
|---|---|---|---|---|---|---|
| T1 | be | repository | `apps/core-api/src/modules/admin/auth/repository.rs`, `apps/core-api/tests/it/admin_session.rs`, `.sqlx/` | `backend-database`, `backend-testing` | `cargo test -p core-api --test it admin_session` (2 tests fail first) | – |
| T2 | be | docs | `docs/modules/admin-auth/README.md`, `docs/modules/admin-accounts/README.md`, `docs/modules/portal-auth/README.md`, `docs/lessons/` | `module-documentation` | `bun run check:refs`; `bun run check:lessons` | T1 |

## Execution Context

- Plan approved: user, 2026-12-31 (Plan stop, flow §5)
- Execution mode: 1 (after the Plan stop; flow §5)
- Session environment: Env: local-dev · Harness: orca 1.4.329 · Session: claude:opus-5.6
- Main executor: claude:sonnet
- Code reviewer: codex:gpt-6-luna high
- Review cap: 5
- Finish: stop before push

## Record

Bug: an action that ends the sessions of an `Account` answers 500 when a sign-in commits at the same time.
Root cause: two revoke statements stamped `now()`, which is older than the new session — evidence: `/tmp/admin-weak-points/T1-red.log`.
Fix: `clock_timestamp()` in both statements (`7f62c56`).
Test: `a_password_change_also_ends_a_session_made_while_it_waited` and
`an_operator_action_also_ends_a_session_made_while_it_waited` — 500 for all five actions before, pass after.
Verification: `backend-verify`, all eight steps, exit 0 on `cae0880`: 585 tests passed. The script tests pass: 289.
Security: F1, low, older than this branch: a follow-up. `docs/reviews/2026-12-31-admin-session-revoke-security.md`.
Review: `docs/reviews/2026-12-31-admin-session-revoke-code-branch-r1.md`, APPROVED at `8465175`; `-r2.md`, APPROVED at `cae0880`.
Related risks: the MFA confirmation uses the fixed statement and has no race test of its own.

UAT: n/a — no screen changes; the HTTP tests cover the race

Lessons: L012 (a shared build cache hid the RED run). L008 owns the rule of the bug.
