# Plan: deadlock at the last-Super-Admin guard

Date: 2026-12-31 · Branch: `bugfix/admin-guard-deadlock` (flow §2.0) · Tier: Bug · Job: bugfix
Modules: [admin-auth](../modules/admin-auth/README.md), [admin-accounts](../modules/admin-accounts/README.md)

## Brief

- Goal: a change of a temporary password, or a reactivate, answers 500 when another account action runs at the same time.
- Expected result: both actions finish, one after the other.
- Non-goals: a migration, a retry after a deadlock, and a change of the guard itself.

## Design

- Symptom: 500 and a rollback. Postgres logs `deadlock detected` in `admin_super_admin_guard()` (UAT run 2 of `admin-web-gaps`).
- Trigger: a create, move, suspend, or reset holds the Super Admin lock, and then needs the `Account` or the Role row that the first action holds.
- Expected result, source: the lock order in the SOP row D12–D14 of admin-accounts: the Super Admin lock comes before the rows.
- Root cause: the trigger takes that lock at COMMIT, after the rows (`20261230110001_create_admin_accounts.up.sql:43`). Two actions fire it without
  taking the lock first: `change_password` when it clears `password_reset_required` (`apps/core-api/src/modules/admin/auth/service.rs`) and
  `reactivate_account` (`apps/core-api/src/modules/admin/accounts/service/accounts.rs:323`). All other writers of the guarded columns take it.
- Fix: both take the lock as the first statement. The password change takes it only for an `Account` with a temporary password, so a normal change
  waits for nobody. The key constant moves to `apps/core-api/src/modules/admin/mod.rs`, because both modules use it.

Coverage: C4 Clear (BR6), C6 Clear (no new state), C8 Clear (D14; reproduced: 3 of 3 tests answered 500), C11 N/A (no contract change), C13 Clear (T1)

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Verification | Depends |
|---|---|---|---|---|---|---|
| T1 | be | service, repository | `apps/core-api/src/modules/admin/mod.rs`, `apps/core-api/src/modules/admin/auth/`, `apps/core-api/src/modules/admin/accounts/`, `apps/core-api/tests/it/` (a new file for the guard races), `.sqlx/` | `backend-database`, `backend-testing` | `cargo test -p core-api --test it admin_guard_races` (3 tests fail first) | – |
| T2 | be | docs | `docs/modules/admin-auth/README.md`, `docs/modules/admin-accounts/README.md` | `module-documentation` | `bun run check:refs` | T1 |

## Execution Context

- Plan approved: user, 2026-12-31 (Plan stop, flow §5)
- Execution mode: 1 (after the Plan stop; flow §5)
- Session environment: Env: local-dev · Harness: orca 1.4.329 · Session: claude:opus-5.6
- Main executor: claude:sonnet
- Code reviewer: codex:gpt-6-luna high
- Review cap: 5
- Finish: push + draft PR

## Record

UAT: n/a — no screen changes; the HTTP tests cover the race

Lessons: PENDING
