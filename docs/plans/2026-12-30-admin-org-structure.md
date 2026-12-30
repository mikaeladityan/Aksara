# Plan: Internal organization as a tree with Positions and Roles

Date: 2026-12-30 · Branch: `feature/admin-accounts-screens` (flow §2.0) · Tier: Full
Modules: [admin-organization](../modules/admin-organization/README.md), [admin-accounts](../modules/admin-accounts/README.md) · Decision: [ADR 0020](../architecture/0020-internal-organization.md)

## Change brief

- The owner rejected the flat model on 2026-12-30. New model: a Division tree, a Position master with a rank, and a Role (Jabatan) = Division × Position
  that holds the keys.
- Replaces T5 and T6 of [accounts and organization](2026-12-30-admin-accounts-screens.md). That plan's sign-in, account screens, and shared parts stay. Both
  plans merge together.
- Look: [chart and Role sheet](../design/admin-org-chart.png), [Positions](../design/admin-org-positions.png), [permissions](../design/admin-org-permissions.png).
- Not in scope: act-as, an approval by rank, import, export, Portal roles.

## Clarifications

- Owner: the full model, the chart, one write key (`admin_org:write`), act-as in a later plan, the databases may be deleted.
- ASSUMPTION: a permission change needs a reason and works on the next request, as today. Removing a key also needs that key (BR8).
- ASSUMPTION: up and down buttons change the rank, no drag. They work with the keyboard and need no new package.
- ASSUMPTION: "Lintas divisi" is stored and shown. It has no effect before a feature uses it.
- ASSUMPTION: `create-admin` on an empty database also makes the Positions C-Level (across Divisions), Manager, Kepala Unit, and Staff.

## Design

### Data

| Table | Columns | Rules in the database |
|---|---|---|
| `admin_divisions` | `id`, `parent_id`, `name`, `status`, `is_system`, `version`, times | FK to itself `RESTRICT`; unique (`parent_id`, `lower(name)`) with `NULLS NOT DISTINCT`; `parent_id <> id` |
| `admin_positions` | `id`, `name`, `rank`, `is_cross_division`, `is_system`, `version`, times | unique `lower(name)`; unique `rank`, deferrable; `is_system` exactly when `rank` is null |
| `admin_roles` | `id`, `division_id`, `position_id`, `version`, times | unique (`division_id`, `position_id`); both FKs `RESTRICT` |
| `admin_role_permissions` | `role_id`, `permission_key` | as the key table of today; `CASCADE` from the Role |
| `admin_accounts` | `role_id` instead of `position_id` | FK `RESTRICT`; the Super Admin guard counts Accounts on a Role of a system Position |

The runtime role gets `DELETE` on the four organization tables. Lock order: structure lock, Super Admin lock, Division, Position, Role, Account, session rows.

### Rules

| ID | Rule |
|---|---|
| OR1 | A Division move onto itself or below itself is 409 `division_cycle`. The depth is at most 10 (409 `limit_reached`) |
| OR2 | A name is unique among siblings; the check ignores case (409 `name_taken`). A Position name is unique everywhere |
| OR3 | A Division is hidden only without an active sub-Division and without an Account in its Roles (409 `has_children`, `has_accounts`). It is shown again only below an active parent (409 `inactive`) |
| OR4 | A Division is deleted only without a sub-Division and without a Role; a Position only without a Role; a Role only without an Account (409 `in_use`) |
| OR5 | A Role is created with no key, on an active Division and a normal Position; a second Role of the pair is 409 `role_exists` |
| OR6 | An Account can move only to a Role of an active Division (409 `inactive`). BR5 to BR8 of today hold, with "Role" in place of "Position" |
| OR7 | A new Position gets the last rank. The order `PUT` sends every normal Position once; another set is 409 `order_stale`. A delete closes the gap |
| OR8 | A system Division, Position, or Role is 409 `system_record` on every change. Only a Super Admin assigns or changes an Account on a system Role (403) |
| OR9 | Rename, move, and key set send `version` (BR17 to BR19). Hide, show, and key set need a `reason`. Every change writes an audit row in its transaction |

### API

| Method | Path | Key |
|---|---|---|
| GET | `/admin/organization` (Divisions with `parent_id`, their Roles, and the Account counts; one answer) | `admin_org:read` |
| POST, PATCH, DELETE | `/admin/divisions`, `/admin/divisions/{id}` | `admin_org:write` |
| POST | `/admin/divisions/{id}/hide`, `/show` | `admin_org:write` |
| GET | `/admin/positions` (all, by rank) | `admin_org:read` |
| POST, PATCH, DELETE, PUT | `/admin/positions`, `/admin/positions/{id}`, `/admin/positions/order` | `admin_org:write` |
| POST, DELETE | `/admin/roles`, `/admin/roles/{id}` | `admin_org:write` |
| GET | `/admin/roles/{id}` | `admin_org:read` |
| PUT | `/admin/roles/{id}/permissions` | `admin_org:write` |
| GET | `/admin/roles/options` (reference `role`; replaces the Position and Division options) | as BR25 |
| POST | `/admin/accounts/{id}/role` (replaces `/position`); the list filter is `role_id` | `admin_accounts:write` |

### Screens

- `/organization`, tab "Bagan": the chart with search (Division, Jabatan, and, with `admin_accounts:read`, Account), fold, zoom 50 to 100 %, and the hidden Divisions below it.
  A click opens the sheet of the Division (name, parent, its Jabatan, add a Jabatan from a Posisi, sub-Division, hide, delete) or of the Jabatan (facts, keys, its
  Accounts, move an Account here, delete). The open sheet is in the URL as an id. Below 768 px the chart is an indented list.
- `/organization?tab=positions`: the ranked Posisi list with up, down, "Ubah", "Hapus", and "Simpan urutan".
- Permission dialog (second version, approved by the owner on 2026-12-30): a module menu, a search, a quick level per module ("Tidak ada", "Lihat", "Penuh"), one card with an explanation
  per permission, "Salin dari Jabatan…", a summary of the change, and the reason. A card that the actor does not hold is off.
- `/positions/[id]` goes away. The account screens say "Divisi · Posisi" for the Jabatan.

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Rules | Verification | Depends |
|---|---|---|---|---|---|---|---|
| T1 | docs | design | `docs/modules/admin-organization/`, `docs/modules/admin-accounts/`, `docs/modules/admin-auth/`, `docs/product-context.md`, `docs/DESIGN.md`, ADR 0015 note | `module-documentation` | – | `bun run check:refs`, `bun run check:workflow` | – |
| T2 | be | database, auth | `apps/core-api/migrations/`, `modules/admin/auth/`, `create_admin`, `uat_seed_admin` | `backend-database`, `backend-auth` | D01, D02, D11, D13, S17 | migrate up and down; auth tests on the new tables (fail first) | T1 |
| T3 | be | organization | `modules/admin/accounts/` Divisions, Positions, Roles, tree | `backend-module`, `backend-endpoint`, `rbac` | A04, D03, D12 to D14, S01, S02, S14 | OR1 to OR9, each with a test; races on the tree, the order, and the pair (fail first) | T2 |
| T4 | be | accounts, contract | `modules/admin/accounts/` accounts and options, `openapi.json`, `packages/api-client` | `backend-endpoint`, `backend-testing` | H, S09, T02, T09 | 401 and 403 of every route; statement counts; `bun turbo run openapi`; contract lock | T3 |
| T5 | fe | BFF, accounts | `features/organization/*.ts`, `features/accounts/`, `/bff/*` | `frontend-api-client`, `rbac` | FA04, FS01, FS11, FS12 | server tests of every handler and action (fail first) | T4 |
| T6 | fe | screens | `/organization`, chart, sheets, Positions, permission dialog; `/positions/[id]` removed | `frontend-ui`, `frontend-forms`, `live-updates`, `sap-fiori` | FU, FF06, FD11, DS | component tests; axe; a look at desktop size | T5 |
| T7 | fe | tests | `apps/admin-web/e2e/` | `frontend-testing` | FQ06 | Playwright, desktop only | T6 |
| T8 | docs | docs | module docs, `docs/prd/README.md`, `AGENTS.md`, lessons | `module-documentation` | – | `bun run check:refs`; no row says `planned` | T7 |

## Ownership

| Track | Owner | Worktree / branch | May write | Must not write |
|---|---|---|---|---|
| docs | this session | main checkout | `docs/` | code |
| be | main executor | its own worktree and branch, `-org-be` | `apps/core-api/`, `openapi.json`, `packages/api-client` | `apps/admin-web/`, `packages/ui/` |
| fe | main executor | the present worktree and branch, `-fe` | `apps/admin-web/`, `packages/` | `apps/core-api/`, `crates/` |

## Execution Context

- Execution mode: `1` (Full execution)
- Approved: design and plan, 2026-12-30, user
- Session environment: `Env: local-dev · Harness: orca 1.4.326 · Session: Claude Opus 5.6`
- Positions: SA=Mikael Aditya N; ARC=Mikael Aditya N; BE=Mikael Aditya N; FE=Mikael Aditya N; QA=Mikael Aditya N
- Main executor: Claude Sonnet workers in Orca worktrees, backend and frontend, a fresh session per launch (user)
- Doc reviewer: `none` (user)
- Code reviewer: Codex, `gpt-6-luna`, effort high, code only, an Orca agent in its own worktree (user)
- Review cap: until APPROVED
- Finish: merge into `feature/foundation` after the owner's sign-off, together with the accounts screens
- GitHub tracking: `no` (no remote)
- UAT: `runs`, desktop only; 7a Playwright, 7b Live QA by a Claude Haiku worker (owner, 2026-12-30)
- Base commit: `8ed5e3c` (code), `8d45166` (docs)
- Databases: `aksara_dev`, `aksara_dev_uat_admin_accounts`, and `aksara_dev_uat_live_qa` are dropped and created again (owner, 2026-12-30)

## Ledger

| Stage | Task | Agent:model | Commit in → out | Command | Exit | Evidence |
|---|---|---|---|---|---|---|
| docs | T1 | Claude Opus | `c43cd19` → `1645ac0` | check:refs, check:workflow | 0 | module docs of the organization, the accounts, and the sign-in |
| build | T2 | Claude Sonnet | `74bb1f8` → `fcbdf7f` | cargo test --workspace, clippy | 0 | 184 unit and 84 HTTP tests; checkpoint after a compaction |
| build | T3, first half | Claude Sonnet | `afe9f68` → `facc961` | cargo test --workspace, clippy | 0 | 187 unit and 119 HTTP tests |
| build | T3, second half, T4 | Claude Sonnet | `2528646` → `cc4e6e4` | cargo test --workspace, clippy | 0 | 191 unit and 144 HTTP tests; contract lock at `cc4e6e4` |
| security | BE gate | Claude Opus | `cc4e6e4` | cargo deny check | 0 | `docs/reviews/2026-12-30-admin-org-be-security.md` |
| review | backend, rounds 1 and 2 | Codex `gpt-6-luna` | `cc4e6e4` → `fc9410e` | cargo test --workspace | 0 | approved in round 2; `docs/reviews/2026-12-30-admin-org-be-code-r2.md` |
| build | T5 | Claude Sonnet | `964eb52` → `b1b7948` | check, test, lint, verify-greps | 0 | 634 admin-web tests |
| build | T6 | two Claude Sonnet workers | `190981d` → `81a5b1c` | check, test, lint, verify-greps | 0 | 788 admin-web tests; pictures compared with `docs/design/` |
| security | FE gate | Claude Opus | `3989967` | bun audit | 0 | `docs/reviews/2026-12-31-admin-org-fe-security.md` |
| build | T7 | Claude Sonnet | `3989967` → `dbc3ae9` | playwright --project=desktop | 0 | 65 cases; it found a sheet that stayed on its skeleton |
| review | frontend, rounds 1 to 4 | Codex `gpt-6-luna` | `4d2a582` → `2f89977` | check, test, lint, playwright | 0 | approved in round 4; `docs/reviews/2026-12-31-admin-org-fe-code-r4.md` |
| uat | 7a | Claude Opus | `2f89977` | playwright --project=desktop | 0 | 68 of 68 |
| uat | 7b, Live QA | Claude Haiku | `2f89977` | – | – | 14 of 15 cases pass, 1 in part; 4 findings, none accepted; `docs/uat/2026-12-31-admin-accounts-organization.md` |
| docs | T8 | Claude Opus | `20bd041` → this commit | check:refs, check:workflow | 0 | no row says `planned` |

## Record

- UAT sign-off: "Oke, sesuai, gabungkan", 2026-12-31, user
- Merge: local, into `feature/foundation` (ADR 0012)
