# Admin auth — API

After the contract lock, `openapi.json` is the source of truth. This file lists
endpoints, permissions, and error cases. It does not copy DTO fields. Paths follow ADR 0005
(`/admin/*`).

| Method | Path | Purpose | Permission | Success | Errors | Status |
|---|---|---|---|---|---|---|
| POST | `/admin/auth/login` | Start a session. Public. Needs the BFF secret header and `X-Client-IP`; body at most 8 KiB | none | 200 | 401 `invalid_credentials`, 413, 422, 429 | implemented |
| POST | `/admin/auth/logout` | Revoke the current session | authenticated | 204 | 401 | implemented |
| GET | `/admin/me` | Own name and email, Division, Position, Role id, permission keys, open references (ADR 0017) | authenticated | 200 | 401 | implemented |
| POST | `/admin/me/password` | Change password; revoke other sessions. Needs the BFF secret header and `X-Client-IP`; every attempt counts in the per-IP login bucket (BR15); body at most 8 KiB | authenticated | 204 | 401, 413, 422, 429 (BR15), 503 | implemented |
| GET | `/admin/me/sessions` | Own active sessions, at most 10 | authenticated | 200 | 401 | implemented |
| DELETE | `/admin/me/sessions/{id}` | Revoke one own session | authenticated | 204 | 401, 404 | implemented |
| POST | `/admin/auth/mfa` | Finish sign-in with a TOTP or recovery code. Public; needs the challenge token and the BFF secret | none | 200 | 401 `invalid_code` or `challenge_expired`, 413, 422, 429, 503 | implemented |
| POST | `/admin/me/mfa/enrollment` | Create a TOTP secret | authenticated | 200 | 401, 403 `password_change_required`, 409 `mfa_already_enrolled`, 429 | implemented |
| POST | `/admin/me/mfa/confirm` | Confirm the secret; return the recovery codes once; end every other session | authenticated | 200 | 401, 403 `password_change_required`, 409 `mfa_not_started` or `mfa_already_enrolled`, 413, 422 `invalid_code`, 429, 503 | implemented |
| POST | `/admin/me/mfa/recovery-codes` | Replace the recovery codes; needs a TOTP code | authenticated | 200 | 401, 403, 413, 422 `invalid_code`, 429, 503 | implemented |

## Notes

- Every `/admin/*` route except login and its code step sits behind `authenticate_admin`. A missing, malformed,
  wrong-audience, revoked, idle, or expired token is 401. A suspended `Account` is 401.
- A wrong current password on `/admin/me/password` is 422 on the field until the lock (then 429, BR15) and counts toward the
  lockout counter of BR4.
- `DELETE /admin/me/sessions/{id}` returns 404 for a session of another `Account` (S05).
- The login answer carries the token. Only the BFF reads it. The browser never sees it (FD02).
- No endpoint needs `Idempotency-Key`: none moves money or quota (S11).
- The login 429 body does not say whether the account exists.

## Notes on errors

- 429 carries `Retry-After`. Login 401 has the code `invalid_credentials` for every cause.
- A 422 for a wrong current password is a field error on `current_password` with the code
  `wrong_password`.
- A Redis failure makes login answer 503 (fail closed).
- A common new password is 422 with the code `password_too_common` on the password field (BR32).

## Notes on MFA

- The sign-in answer has a `status`: `authenticated` with a token, or `mfa_required` with a challenge token.
- An `Account` without MFA gets 403 `mfa_enrollment_required` on every route that BR26 does not open.
- The routes that take a code need the BFF secret header and `X-Client-IP` (BR5, BR13). Body at most 8 KiB.
- A wrong code is 401 in the sign-in and 422 in a session. A 401 in a session would sign the user out.
- The MFA reset of another `Account` is in `../admin-accounts/api.md`.
