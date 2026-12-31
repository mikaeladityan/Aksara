# Portal auth — API

After the contract lock, `apps/core-api/openapi.json` is the source of truth. This file lists endpoints,
permissions, and error cases. It does not copy DTO fields.

"BFF" means: the route trusts `X-Client-IP` only with the secret header of the Portal BFF, else it counts the socket address (as admin-auth
BR13). It has a body limit of 8 KiB, and can answer 413, 422, 429 with `Retry-After`, and 503 when Redis fails (closed).

| Method | Path | Purpose | Permission | Success | Errors | Status |
|---|---|---|---|---|---|---|
| POST | `/portal/auth/registrations` | Start a registration. BFF | none | 202 | – | implemented |
| POST | `/portal/auth/registrations/open` | Read the name and email behind a token. Changes nothing. BFF | none | 200 | 404 `link_invalid` | implemented |
| POST | `/portal/auth/registrations/confirm` | Create the account with its password. BFF | none | 204 | 404 `link_invalid`, 422 `password_too_common` | implemented |
| POST | `/portal/auth/login` | Start a session. BFF | none | 200 | 401 `invalid_credentials` | implemented |
| POST | `/portal/auth/logout` | End the current session | authenticated | 204 | 401 | implemented |
| POST | `/portal/auth/password-resets` | Ask for a reset link. BFF | none | 202 | – | implemented |
| POST | `/portal/auth/password-resets/open` | Check a token. Changes nothing. BFF | none | 204 | 404 `link_invalid` | implemented |
| POST | `/portal/auth/password-resets/confirm` | Save the new password. BFF | none | 204 | 404 `link_invalid`, 422 `password_too_common` | implemented |
| POST | `/portal/auth/google/start` | Return the Google address and a sealed flow token. BFF | none | 200 | 503 `google_unavailable` | implemented |
| POST | `/portal/auth/google/finish` | Trade the code. Answers a session or a link challenge. BFF | none | 200 | 401 `google_flow_invalid`, 409 `google_other_identity`, 409 `google_confirm_email`, 422 `google_email_unverified`, 503 `google_unavailable` | implemented |
| POST | `/portal/auth/google/link` | Link with the password and start a session. BFF | none | 200 | 401 `invalid_credentials`, 401 `challenge_expired`, 409 `google_other_identity` | implemented |
| GET | `/portal/me` | Own profile | authenticated | 200 | 401 | implemented |
| POST | `/portal/me/password` | Change the password, end other sessions. BFF | authenticated | 204 | 401, 409 `no_password`, 422 `wrong_password`, `same_password`, `password_too_common` | implemented |
| GET | `/portal/me/sessions` | Own active sessions, at most 10 | authenticated | 200 | 401 | implemented |
| DELETE | `/portal/me/sessions/{id}` | End one own session | authenticated | 204 | 401, 404 | implemented |

## Notes

- The 202 answers are empty. They say nothing about the account or about the mail limit (BR5, BR11, BR21).
- `link_invalid` covers an expired, used, replaced, and forged token. One answer gives no hint.
- Tokens travel in a request body, never in a path or query of the API.
- `google/finish` and `google/link` give 409 only to a person who proved the email at Google. It is no account search.
- The session token goes to the BFF only (FA02).
- S11 covers money, quota, financial documents, and external effects. Only the three mail routes are in its reach, and each has its approved
  exception (README → SOP decisions). Sign-in, sign-out, a password change, and the end of a session need no `Idempotency-Key`: a replay finds the
  old password or the ended session.

## Source of the shown values

| Name in `ui.md` | Endpoint | Source |
|---|---|---|
| `name`, `email` | `GET /portal/me` | `portal_accounts` |
| `has_password` | `GET /portal/me` | derived: `password_hash` is not null |
| `google_linked` | `GET /portal/me` | derived: a `portal_identities` row with `google` exists |
| `name`, `email` of a link | `POST /portal/auth/registrations/open` | `portal_registrations` |
| `email` of the link page | `POST /portal/auth/google/finish` | `portal_accounts`, only in the link challenge answer |
| address, `last_seen_at` | `GET /portal/me/sessions` | `portal_sessions.ip`, `last_seen_at` |
| device | `GET /portal/me/sessions` | the BFF makes a short name from `portal_sessions.user_agent` |
| current | `GET /portal/me/sessions` | derived: the row is the session of the request |

## Contract changes

| Date | Change | Breaking (H06) | Plan |
|---|---|---|---|
| 2026-12-31 | New route group `/portal/*` | no | portal-auth |
