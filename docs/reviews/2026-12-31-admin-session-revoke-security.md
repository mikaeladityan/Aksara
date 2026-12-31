## Security Review — admin session revoke, backend track

Target: `8d23d1e..a1e7c9c` (T1, T2). Reviewer: the building session (`backend-security-review`).
The findings are recorded only. No fix is applied.

Routes reviewed: 6 routes that reach the changed statements: `/admin/me/password`, `/admin/me/mfa/confirm`, and
`/admin/accounts/{id}/sessions/revoke`, `password-reset`, `mfa-reset`, `suspend`. The diff changes no route, DTO,
permission, migration, or dependency. Each handler file of admin-accounts has one permission check per route (count only).

### 🔴 Must fix

None found.

### 🟡 Should fix

1. **F1, low. `apps/core-api/src/modules/admin/auth/service.rs` (`change_password`) and `service/mfa.rs`
   (`lock_own_account`): the session of the caller is not checked again under the `Account` lock (D14, S25).**
   This is older than the diff. It comes from reading the code; no test reproduces it.
   Risk: an operator ends all sessions while a request of a stolen session waits for the row lock. The request then
   continues. `change_password` still needs the current password, and it sets the password that the caller chose.
   MFA confirmation and recovery code renewal use the same lock helper and still need a TOTP code.
   Suspend and password reset are safe for a password change: it checks the status and the password under the lock.
   Fix: under the lock, check that the session of the caller is live (`revoked_at IS NULL` and
   `expires_at > clock_timestamp()`). Answer 401 when it is not. Add one test per path with the lock held.

   Disposition: a follow-up, not fixed here. It is older than this branch, and it changes the auth rules, which needs a higher tier
   (`bug-fix` §6). `docs/modules/admin-auth/README.md` lists it under Known limits.

### Coverage (owasp.md)

- Idempotency: n/a: no money, quota, document, or external effect. A repeated revoke changes no row.
- Race conditions: found: finding F1. The fixed race has tests for the password change and the four operator actions.
  The MFA confirmation shares the fixed statement and has no race test of its own.
- N+1: not found: each changed function runs one `UPDATE`.
- Checked, not found: A01–A06, A08–A10, API1, API3–API6, API8–API10
- A07, API2: found: finding F1
- API7: n/a: no outbound request in this change

### ✅ Checked, no issue

- SQL is static and bound (D04). Only the value of `revoked_at` changed.
- `clock_timestamp()` runs after the lock wait, so `admin_sessions_revoked_ck` accepts the row (D07, L008).
- `revoke_session` still stamps `now()`. Its caller names a session that was committed before.
- The only time checks between columns are on `admin_sessions` (`created_at` with `expires_at`, `last_seen_at`, `revoked_at`).
- The audit row is in the same transaction as the revoke (S02). Its count now includes the session of the parallel sign-in.
- A sign-in locks the `Account` row and checks the status and the password again before it stores a session.
- No new log line, secret, or environment variable (S03, S04).

### Abuse-case walk

| Endpoint | 1 tamper | 2 repeat | 3 low-priv | 4 other Tenant | 5 amount | 6 posted | 7 file/CSV |
|---|---|---|---|---|---|---|---|
| POST /admin/me/password | ok: own `Account` only (S05) | ok: password rechecked under lock | ok: own row only | n/a: no Tenant | n/a | n/a | n/a |
| POST /admin/me/mfa/confirm | ok: own `Account` only | ok: already confirmed is refused | ok: own row only | n/a | n/a | n/a | n/a |
| POST /admin/accounts/{id}/sessions/revoke | ok: id and reason only | ok: no live row left | ok: permission and BR8 | n/a | n/a | n/a | n/a |
| POST /admin/accounts/{id}/password-reset | ok | ok: rate limit (BR14) | ok: permission and BR8 | n/a | n/a | n/a | n/a |
| POST /admin/accounts/{id}/mfa-reset | ok | ok: `invalid_state` | ok: permission and BR8 | n/a | n/a | n/a | n/a |
| POST /admin/accounts/{id}/suspend | ok | ok: `invalid_state` | ok: permission and BR8 | n/a | n/a | n/a | n/a |
