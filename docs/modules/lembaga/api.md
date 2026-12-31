# Lembaga — API

After the contract lock, `apps/core-api/openapi.json` is the source of truth. Status of every item: implemented (stage 1).

"Tenant route" means: a path under `/portal/tenant`. It acts on the active Lembaga of the session. The path, the query, and the body never name a Lembaga (S09).
Each tenant route can answer 400 `bad_request` (no or a malformed `X-Expected-Tenant`), 401, 409 `no_active_tenant`, 404 `not_a_member`, and 409 `tenant_changed`.
The table lists only the further errors of a tenant route. Every route with an id, a query, or a body can also answer 400 `bad_request` and 422 `validation_error`.

| Method | Path | Purpose | Permission | Success | Errors |
|---|---|---|---|---|---|
| GET | `/portal/me/tenants` | Own Lembaga, at most 100, a closed one only for its Pemilik. Also the active one with the own roles and permission keys | authenticated | 200 | 401 |
| PUT | `/portal/me/active-tenant` | Switch. The one request that names a Lembaga; the service checks the membership | authenticated | 204 | 401, 404 |
| POST | `/portal/me/tenants/{id}/reopen` | Reopen a closed Lembaga | authenticated, `tenants:close` in it | 204 | 401, 404, 409 `invalid_state` |
| POST | `/portal/tenants` | Create. The new Lembaga becomes active. `Idempotency-Key` | authenticated | 201 | 401, 409 `owner_limit`, 422 |
| GET | `/portal/regions/options` | Regencies and cities for a choice, by search text | authenticated | 200 | 401, 422 |
| GET | `/portal/me/invitations` | Own open invitations, at most 100 | authenticated | 200 | 401 |
| GET | `/portal/me/invitations/{id}` | One own open invitation | authenticated | 200 | 401, 404 |
| POST | `/portal/me/invitations/{id}/accept` | Become a member. The Lembaga becomes active | authenticated | 204 | 401, 404, 409 `invitation_ended`, `owner_limit` |
| POST | `/portal/me/invitations/{id}/decline` | Decline | authenticated | 204 | 401, 404, 409 `invitation_ended` |
| GET | `/portal/tenant` | Profile and own roles | membership | 200 | – |
| PATCH | `/portal/tenant` | Edit the profile | `tenants:write` | 200 | 403, 409 `stale_version`, 422 |
| POST | `/portal/tenant/close` | Close, with the typed name and a reason | `tenants:close` | 204 | 403, 422 `name_mismatch` |
| POST | `/portal/tenant/leave` | Leave | membership | 204 | 409 `last_owner` |
| GET | `/portal/tenant/members` | Member list, keyset pagination (D10) | `members:read` | 200 | 403, 504 `timeout` |
| PUT | `/portal/tenant/members/{id}/roles` | Replace the roles, with a reason | `members:write` | 200 | 403, 404, 409 `last_owner`, `owner_limit`, `stale_version`, 422 |
| POST | `/portal/tenant/members/{id}/remove` | Remove, with a reason | `members:write` | 204 | 403, 404, 409 `last_owner`, `own_membership`, 422 |
| GET | `/portal/tenant/invitations` | Open invitations, keyset pagination | `members:read` | 200 | 403, 504 `timeout` |
| POST | `/portal/tenant/invitations` | Invite one email. `Idempotency-Key`. BFF | `members:write` | 201 | 403, 409 `already_member`, `already_invited`, 422, 429 |
| POST | `/portal/tenant/invitations/{id}/resend` | New 7 days and a new mail. `Idempotency-Key`. BFF | `members:write` | 204 | 403, 404, 409 `invitation_ended`, 429 |
| POST | `/portal/tenant/invitations/{id}/withdraw` | Withdraw | `members:write` | 204 | 403, 404, 409 `invitation_ended` |

"BFF" has the meaning of [portal-auth](../portal-auth/api.md): the client address counts only with the secret header, and a limit per address answers 429 or 503.

## Notes

- A route with an `Idempotency-Key` can also answer 409 `idempotency_in_progress` and 422 `idempotency_key_reused`.
- 429 `invitation_limit` carries `Retry-After`. The limit per client address also answers 429, and 503 when Redis fails.
- The contract marks `GET /portal/tenant`, a leave, and a reopen as `authenticated`: the service checks the membership, and for a reopen the role.
- An invitation of another email is 404 `not_found`.

- **Guard against a second tab.** Each call of the web app to a tenant route sends `X-Expected-Tenant`, the id that the page shows. When it differs from the
  active Lembaga, the API answers 409 `tenant_changed` and does nothing. The header can only refuse. It never chooses a Lembaga (AB2, AB12). A tenant route without the header answers
  400 `bad_request`, so no caller forgets it.
- **Two levels of rights.** `members:write` opens the route. The service asks for `members:admin` when the target holds, or the request gives, the role Pemilik or
  Admin Lembaga (BR5).
- `already_member` and `already_invited` tell only about this Lembaga. No answer tells whether an email has a Portal account (BR9).
- When the mail limit of one address is reached, the invitation still exists and the answer is the same. The mail does not leave (AB13).
- A close, a leave, and a removal clear the active Lembaga of each session that points to it. The next request there gets 409 `no_active_tenant`. A request that
  already waited for the lock gets 404 `not_a_member`. The next `GET /portal/me/tenants` then names no active one.

## List query

| Endpoint | Param | Values | Default |
|---|---|---|---|
| members | `sort` | `name`, `joined_at` | `name` |
| members | `role` | one of the five roles | all |
| invitations | `sort` | `expires_at` | `expires_at` |
| both | `cursor`, `limit` | keyset cursor; 1–100 | –, 20 |

## Source of the shown values

| Name in `ui.md` | Source |
|---|---|
| `name`, `kind`, `city_code`, `created_at`, `version`, `status` | `tenants`; `status` is derived from `closed_at` |
| `tenant_name` | `tenants.name`, in the answers about an invitation |
| `city` | the name of `city_code` in the region list |
| `delete_after` | derived: `closed_at` plus 30 days |
| `roles`, `joined_at` | `portal_members` |
| member `name`, `email`; `inviter_name` | `portal_accounts` |
| invitation `email`, `roles`, `expires_at` | `portal_invitations` |
| `active`, `permissions` | the session, and the role map in code |

## Contract changes

| Date | Change | Breaking (H06) | Plan |
|---|---|---|---|
| 2026-12-31 | New routes under `/portal/tenants`, `/portal/tenant`, `/portal/me`, and `/portal/regions` | no | [plan](../../plans/2026-12-31-lembaga.md) |
