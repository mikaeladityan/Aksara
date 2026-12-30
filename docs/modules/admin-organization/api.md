# Admin organization — API

After the contract lock, `openapi.json` is the source of truth. Every route is behind `authenticate_admin` (401) and its key (403).

| Method | Path | Purpose | Key | Success | Errors | Status |
|---|---|---|---|---|---|---|
| GET | `/admin/organization` | All Divisions with `parent_id`, status, their Roles, and the Account counts | `admin_org:read` | 200 | 401, 403 | implemented |
| POST | `/admin/divisions` | Create, with an optional parent | `admin_org:write` | 201 | 404 parent, 409 `name_taken`, `inactive`, `limit_reached`, `system_record`, 422 | implemented |
| PATCH | `/admin/divisions/{id}` | Rename or move; `version` | `admin_org:write` | 200 | 404, 409 `stale_version`, `division_cycle`, `name_taken`, `inactive`, `limit_reached`, `system_record`, 422 | implemented |
| POST | `/admin/divisions/{id}/hide`, `/show` | Hide or show, with a reason | `admin_org:write` | 200 | 404, 409 `has_children`, `has_accounts`, `inactive`, `invalid_state`, `system_record`, 422 | implemented |
| DELETE | `/admin/divisions/{id}` | Delete an unused Division | `admin_org:write` | 204 | 404, 409 `in_use`, `system_record` | implemented |
| GET | `/admin/positions` | All Positions by rank, with the Role count | `admin_org:read` | 200 | 401, 403 | implemented |
| POST | `/admin/positions` | Create at the last rank | `admin_org:write` | 201 | 409 `name_taken`, `limit_reached`, 422 | implemented |
| PATCH | `/admin/positions/{id}` | Name and "Lintas divisi"; `version` | `admin_org:write` | 200 | 404, 409 `stale_version`, `name_taken`, `system_record`, 422 | implemented |
| PUT | `/admin/positions/order` | The new order: `id` and `version` of each normal Position | `admin_org:write` | 200 | 409 `order_stale`, 422 | implemented |
| DELETE | `/admin/positions/{id}` | Delete an unused Position | `admin_org:write` | 204 | 404, 409 `in_use`, `system_record` | implemented |
| POST | `/admin/roles` | Create from a Division and a Position | `admin_org:write` | 201 | 404, 409 `role_exists`, `inactive`, `limit_reached`, `system_record`, 422 | implemented |
| GET | `/admin/roles/{id}` | Detail with its keys | `admin_org:read` | 200 | 404 | implemented |
| PUT | `/admin/roles/{id}/permissions` | Replace the key set; reason, `version` | `admin_org:write` | 200 | 403 `permission_not_held`, 404, 409 `stale_version`, `system_record`, 422 `unknown_key`, `missing_prerequisite` | implemented |
| DELETE | `/admin/roles/{id}` | Delete a Role without an Account | `admin_org:write` | 204 | 403 `permission_not_held`, 404, 409 `in_use`, `system_record` | implemented |
| GET | `/admin/roles/options` | Choices for a form: "<Division> · <Position>" with the path of the parents | reference `role` | 200 | 422, 429, 503, 504 | implemented |
| GET | `/admin/permissions` | The registry | `admin_org:read` | 200 | 401, 403 | implemented |

Order of the checks: 401, the 422 checks without a stored row (the extractor runs before the handler, as in every route), 403 for the key, the locks, 404, `system_record`, `stale_version`, the no-op check, then the rules of the row.
A `permission_not_held` or a 422 of keys names each key in `details`.
