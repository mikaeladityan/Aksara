# <Module name> — API

After the contract lock, `apps/core-api/openapi.json` is the source of truth. This file lists
endpoints, permissions, and error cases. It does not copy DTO fields.

`<group>` is `/admin` or `/portal`: the route group of the identity (`backend-dev-flow/references/rules/api.md`,
ADR 0006). A domain module lists the routes of each identity that exposes it.

| Method | Path | Purpose | Permission | Success | Errors | Status |
|---|---|---|---|---|---|---|
| GET | `<group>/<module>` | List, keyset pagination (D10) | `<module>:read` | 200 | 401, 403, 504 `timeout` (ADR 0011) | planned |
| POST | `<group>/<module>` | Create | `<module>:create` | 201 | 401, 403, 409, 422 | planned |

## List query

| Param | Values | Default |
|---|---|---|
| `sort` | `created_at`, `number` (enum, D05) | `created_at` |
| `cursor`, `limit` | keyset cursor; 1–100 | –, 25 |

## Contract changes

| Date | Change | Breaking (H06) | Plan |
|---|---|---|---|
| YYYY-MM-DD | <change> | no | [plan](../../plans/YYYY-MM-DD-<topic>.md) |
