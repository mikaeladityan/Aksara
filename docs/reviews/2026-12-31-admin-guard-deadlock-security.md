## Security Review — admin-guard-deadlock (backend)

Date: 2026-12-31 · Diff: `0bcb03e..c64b059` · Reviewer: the building session (the code review is separate, flow §7).
Plan: `docs/plans/2026-12-31-admin-guard-deadlock.md`.

Routes reviewed: 2. `POST /admin/me/password`, `POST /admin/accounts/{id}/reactivate`. No route, DTO, permission, or migration changed.

### 🔴 Must fix

None.

### 🟡 Should fix

1. **F1. `apps/core-api/tests/it/admin_guard_races.rs` — no test proves that a normal password change waits for nobody (T11).**
   Risk: a later change can drop `AND password_reset_required`. Every password change then queues on one global lock, and all tests still pass.
   Fix: add a test. Hold the Super Admin lock in another transaction, send a normal change with a timeout, and expect 204.
   Disposition: accepted, fixed in 37ec990
2. **F2. `apps/core-api/src/modules/admin/auth/service.rs` (`change_password`) — a refused change also takes the global lock (S22).**
   Risk: low. A session with a temporary password and a wrong current password writes no guarded column, but holds the lock until its commit.
   The IP limit and the account lock bound the number of attempts, and no Argon2 work runs under the lock.
   Fix: take the lock only when `hash` is `Some`.
   Disposition: accepted, fixed in 37ec990

### Note, no action on this branch

- The comment in `20261230110001_create_admin_accounts.up.sql` still says that the key constant is in the repository. It is now in
  `modules/admin/mod.rs`. A merged migration must not change (D01). Correct the text in the next migration of the guard.

### Checked

- **Writers of the guarded columns** (`status`, `role_id`, `password_reset_required`): move, suspend, reactivate, and reset take the lock
  as the first statement. The temporary password change takes it first through the conditional statement. Create takes it too.
  Unlock, profile edit, sign-in, and MFA write none of these columns.
- **Flag change between the lock statement and the row lock:** only a reset sets the flag on an existing `Account`. It sets
  `password_changed_at` in the same `UPDATE`. `same_password` compares that value under the row lock, so the change is refused and writes
  no guarded column.
- **Lock order:** Super Admin, then Role, `Account`, session. No path in the diff takes the lock after a row.
- **SQL:** both statements use `query!` with bound parameters. No string-built SQL (D04).
- **Authorization:** unchanged. `reactivate` still calls `actor.require(Permission::AdminAccountsWrite)` and the ceiling check (BR8).
  The password change still reads and writes only the row of `actor.user_id()` (S05).
- **Dependencies:** none changed. `cargo deny check`: advisories, bans, licenses, and sources ok.

### Coverage (owasp.md)

- Idempotency: n/a: no money, quota, financial-document, or external-effect POST.
- Race conditions: checked the lock order and the three race tests. A repeat of `reactivate` is 409 `invalid_state` under the row lock.
- N+1: not found: each route adds one statement, outside any loop.
- Checked, not found: A01–A10, API1–API10.

### Abuse-case walk

| Endpoint | 1 tamper | 2 repeat | 3 low-priv | 4 other Tenant | 5 amount | 6 posted | 7 file/CSV |
|---|---|---|---|---|---|---|---|
| POST /admin/me/password | ok (S05) | ok (old password refused) | ok (own row only) | n/a: no Tenant data | n/a | n/a | n/a |
| POST /admin/accounts/{id}/reactivate | ok (body holds a reason only) | ok (409, D12) | ok (403, BR8) | n/a: no Tenant data | n/a | n/a | n/a |
