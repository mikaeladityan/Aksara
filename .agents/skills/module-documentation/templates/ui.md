# <Module name> — UI

App: `apps/admin-web` | `apps/portal-web` | `apps/exam-web` (the identity that uses the screens; ADR 0005). Design rules: `docs/DESIGN.md`.
Feature code: `apps/<app>/src/lib/features/<module>/`.

This file is written first on a change with screens (`feature-design` step 3). `api.md` lists
the endpoints that the `Elements` tables name; `data.md` holds the fields they show.

## Screen flow

Places and connection lines (`feature-design` step 3). One node per screen or dialog, one edge
per action that moves the user. Mark the entry point per role. Keep it under 12 nodes; split
a bigger flow by role.

```mermaid
flowchart LR
  list["/<module> list"] -->|"+ New"| new["/<module>/new"]
  new -->|"save"| detail["/<module>/[id]"]
  list -->|"row"| detail
  detail -->|"archive"| confirm{{"Archive dialog"}}
  confirm -->|"confirm"| list
```

## Screens

`Floorplan` comes from `frontend-ui/references/ux-decisions.md` §1–§2 (DS-F01): `List`,
`Worklist`, `Object page`, `Sheet`, `Wizard`, `Overview`, or `Sign-in`.

| Route | Purpose | Floorplan | Permission checked in the BFF | Actions (permission) | Status |
|---|---|---|---|---|---|
| `/<module>` | List | List | `<module>:read` | archive (`<module>:delete`) | planned |
| `/<module>/new` | Create form | Object page | `<module>:create` | save | planned |

## Elements

One table per screen or dialog. Write the data names and the action names; the DTO and the
route file are the source after the contract lock. The endpoint column is a method and a
path, not a DTO. A read may be one endpoint per screen; a write stays on the resource that owns
the invariant (D12–D14, S10).

### List `/<module>`

```wireframe
Sidebar @sidebar | <Module name> | + New @primary
Search | Status | Reset filter @muted
Table @table
< Previous | Next > @muted
```

| Element | Data shown (names) | Action → endpoint | Permission | AC |
|---|---|---|---|---|
| Table row | `number`, `status`, `region`, `created_at` | open → `/<module>/[id]` | `<module>:read` | AC1 |
| Search, Status | – | filter → `GET /portal/<module>?q&status` | `<module>:read` | AC2 |
| + New | – | → `/<module>/new` | `<module>:create` | – |
| Archive (row menu) | – | `POST /portal/<module>/{id}/archive` | `<module>:delete` | AC4 |

## Permission matrix

Role × action. Every cell is `allow` or `deny`; an empty cell is a defect. Roles come from
`README.md` → Actors and permissions.

| Action (permission) | <Role A> | <Role B> |
|---|---|---|
| read list and detail (`<module>:read`) | allow | allow |
| create (`<module>:create`) | allow | deny |
| archive (`<module>:delete`) | allow | deny |

## List loading mode (user decision, FD04)

Ask the user for every list screen: "Mode daftar untuk <screen>? 1 = paginasi (default),
2 = infinite scroll, 3 = infinite scroll + virtualisasi". Never pick silently.

| Screen | Mode | Page size | `maxPages` (modes 2, 3) | `staleTime` | Decided |
|---|---|---|---|---|---|
| list | paged | 20 | – | 30 s | <date, by user> |

## List state in the URL (FD04)

| URL param | Control | Default |
|---|---|---|
| `q` | search input; only when it can hold no name or email (FS11) | empty |
| `status` | select | all |

## Forms

| Form | Fields (from DTO) | Server errors mapped | Status |
|---|---|---|---|
| create | names only, for example `number`, `outlet_id` | 409 → `number`, 422 → fields | planned |

Map every 5xx to the shared generic text; never design a custom 5xx text (FS06).

## Live updates (`live-updates`)

Every edit form has the DS-M09 banner; do not list it. Name only a screen that needs more.

| Screen | Channel | Reason |
|---|---|---|
| <import progress> | SSE, polling as the fallback (FD12) | <a job runs for minutes> |

## States

Loading, empty, error, and no-permission states for each screen. Note any state that differs
from the standard in `docs/DESIGN.md`.
