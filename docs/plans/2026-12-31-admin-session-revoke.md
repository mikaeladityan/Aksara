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

UAT: n/a — no screen changes; the HTTP tests cover the race

Lessons: none — L008 already owns the rule
