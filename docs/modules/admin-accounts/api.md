# Admin accounts — API

After the contract lock, `openapi.json` is the source of truth. This file lists
endpoints, permissions, and error cases. It does not copy DTO fields. Paths follow ADR 0005
(`/admin/*`). Every route is behind `authenticate_admin` (401) and a key (403). A reset
Account gets 403 `password_change_required` on all of them (BR2).

## Accounts

| Method | Path | Purpose | Permission | Success | Errors | Status |
|---|---|---|---|---|---|---|
| GET | `/admin/accounts` | List with Division and Position names, status, lock, last login, live session count; keyset | `admin_accounts:read` | 200 | 401, 403, 422, 504 `timeout` | implemented |
| POST | `/admin/accounts` | Create with a first password (BR1) | `admin_accounts:write` | 201 | 401, 403 `permission_not_held`, 409 `email_taken`, 409 `inactive`, 422 | implemented |
| GET | `/admin/accounts/{id}` | Detail; `all_permissions` is true for a system Role (BR8 UX) | `admin_accounts:read` | 200 | 401, 403, 404 | implemented |
| PATCH | `/admin/accounts/{id}` | Edit name and email; `version` required (BR24) | `admin_accounts:write` | 200 | 401, 403 `permission_not_held`, 404, 409 `email_taken`, `own_account`, `stale_version`, 422 | implemented |
| POST | `/admin/accounts/{id}/role` | Move to another Role, with a reason; `version` required (BR24) | `admin_accounts:write` | 200 | 401, 403 `permission_not_held`, 404, 409 `own_account`, `inactive`, `last_super_admin`, `stale_version`, 422 | implemented |
| POST | `/admin/accounts/{id}/suspend` | Suspend, revoke sessions, with a reason | `admin_accounts:write` | 200 | 401, 403 `permission_not_held`, 404, 409 `own_account`, `last_super_admin`, `invalid_state`, 422 | implemented |
| POST | `/admin/accounts/{id}/reactivate` | Back to active, with a reason | `admin_accounts:write` | 200 | 401, 403 `permission_not_held`, 404, 409 `invalid_state`, 422 | implemented |
| POST | `/admin/accounts/{id}/unlock` | Clear the lockout, with a reason | `admin_accounts:write` | 200 | 401, 403 `permission_not_held`, 404, 409 `own_account`, 422 | implemented |
| POST | `/admin/accounts/{id}/password-reset` | Set a temporary password, flag, revoke sessions, with a reason; body at most 8 KiB; needs the BFF secret header and `X-Client-IP`; rate limited (BR14) | `admin_accounts:write` | 200 | 401, 403 `permission_not_held`, 404, 409 `own_account`, `last_super_admin`, 413, 422, 429, 503 | implemented |
| POST | `/admin/accounts/{id}/mfa-reset` | Remove the MFA of an Account, end its sessions, with a reason (admin-auth BR31) | `admin_accounts:write` | 200 | 401, 403 `permission_not_held`, 404, 409 `own_account`, `invalid_state`, 422 | implemented |
| POST | `/admin/accounts/{id}/sessions/revoke` | End every session, with a reason | `admin_accounts:write` | 200 | 401, 403 `permission_not_held`, 404, 409 `own_account`, 422 | implemented |

## Organization

The endpoints of Divisions, Positions, Roles, and `GET /admin/roles/options` are in [admin-organization](../admin-organization/api.md).

## Stale-version check (BR24)

`PATCH /admin/accounts/{id}` and `POST /admin/accounts/{id}/role` need `version` (an integer, 1 or more; else 422). The checks run in this order, and the first failure answers:

1. 401, then the 422 checks that need no stored row (the extractor runs before the handler), then 403 for the key;
2. the locks; 404 when a row is missing;
3. 403 `permission_not_held` (BR8), so a caller without the right learns nothing about the row;
4. 409 `stale_version`; then the no-op check (BR19): 200, no write, no audit row;
5. the rules of the row (`own_account`, `inactive`, `last_super_admin`, `email_taken`), the conditional `UPDATE`, and the audit row.

A 200 returns the new `version`. The status actions take no `version` and answer `invalid_state` instead.

## Endpoints of admin-auth that serve this module

`GET /admin/me` holds `password_reset_required` and `all_permissions`. `POST /admin/me/password` clears
the flag. While it is set, every other authenticated route gives 403 `password_change_required` (BR2).

## List query

| Param | Values | Default |
|---|---|---|
| `q` (accounts) | 3 to 100 characters with a run of 3 letters or digits (BR12a), matched on `name` and `email`; the BFF sends it from a POST body, never from the browser URL (FS11) | – |
| `status` (accounts) | `active`, `suspended` | all |
| `role_id` | uuid | – |
| `sort` | `name`, `email`, `created_at` (enum, D05). `last_login_at` is nullable, so it is not a sort key (`platform::pagination::SortKey`) | `name` |
| `dir` | `asc`, `desc` | `asc` |
| `cursor`, `limit` | keyset cursor; 1 to 100 | –, 20 |

**Query cost.** The page is read in `begin_list_read` (one read-only snapshot, 5 s statement
timeout, custom plan per request). A `q` runs the hybrid search: a window walk of 5 000 rows of
the sort index, then, only when that holds less than one page, the trigram read. A query over
5 s is 504 `timeout`.

## Notes on errors

- Every 409 and 403 code above is a stable `code` in the error body. 422 is a field error.
- `permission_not_held` names no key in the top-level message: `details` holds one `FieldError`
  row per rejected key (`path: "permissions"`, `message: <key>`), so the UI can mark them.
- The password-reset and create bodies are never logged (S03). The temporary password is never
  in a response.
