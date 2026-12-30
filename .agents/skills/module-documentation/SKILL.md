---
name: module-documentation
description: 'Templates and rules for module docs in docs/modules/: README (PRD-lite), data.md, flow.md, api.md, ui.md. Use when a design writes or changes a module, when behavior, data, API, or screens change, when docs and code disagree, or for "dokumentasi modul", "bikin PRD", "ERD".'
---

# Module Documentation

Each module has one folder: `docs/modules/<module>/`. The name matches
`apps/core-api/src/modules/<module>/` and `apps/<app>/src/lib/features/<module>/`. An identity module
keeps a docs name with its identity (`admin-auth`, `portal-auth`); its README names the code path
(`modules/admin/auth/`, ADR 0006). The folder describes
the module as it is designed now, for the backend and the frontend together. It is permanent:
every change that alters the module updates it. `feature-context-load` reads it before code.

This replaces a per-change spec. The per-change part (tasks, owners, order) lives in the plan
(`feature-plan`).

## Files

Write only the files that the module needs. An empty template is noise. A Full change writes
the whole set it needs. A Standard change edits only the touched files and sections (the
delta); it does not create a file the change does not touch. Fast and Bug edit module docs only
when they change documented behavior.

| File | Required when | Template |
|---|---|---|
| `README.md` | Always. Include `Abuse cases` when the module touches money, quota, participant data, permissions, exports, or Tenant-owned data | `templates/README.md` |
| `data.md` | The module owns tables | `templates/data.md` |
| `flow.md` | A multi-step flow, a status lifecycle, a job, or a cross-module call exists | `templates/flow.md` |
| `api.md` | The module has endpoints | `templates/api.md` |
| `ui.md` | The module has screens in a web app. Written first on such a change (`feature-design` step 3): screen flow, elements per screen, permission matrix. **Transition:** these three sections are required for a new module and for every screen a change touches. An untouched screen of an existing `ui.md` keeps its old sections | `templates/ui.md` |

`docs/modules/README.md` is the index: one line per module with its status. Add the line when you
create a module folder.

## Rules

1. **One fact, one place.** Do not repeat a fact in two files. Link to it: `see data.md#orders`.
2. **The code wins after it exists.** `openapi.json` is the contract source after the contract
   lock. `api.md` names endpoints, permissions, and error cases. It never copies DTO fields.
   Migrations are the schema source. `data.md` shows the model and the decisions, not every
   column type. `ui.md` → `Elements` names data and endpoints; it copies no DTO shape.
   **Consumer rule** (this rule's owner). It applies to a module with screens. Every
   endpoint in `api.md` has a consumer. A consumer is an `Elements` row, a job in `flow.md`,
   or an external caller. Name an external caller in the endpoint's `Purpose` cell. A module
   without screens is exempt.
3. **Mark the status of each item:** `implemented`, `planned (<plan path>)`, or `removed`. An
   agent must see what exists today. The `Status` column of `docs/modules/README.md` uses the
   product vocabulary of `docs/prd/README.md` (`idea` … `implemented`).
4. **Diagrams are Mermaid** (`erDiagram`, `stateDiagram-v2`, `sequenceDiagram`, `flowchart`).
   No images. `ui.md` may add one `wireframe` fenced block per screen
   (`design-board/references/wireframe.md`). `design-board` renders both. A sequence message
   holds no `;` (it ends the statement) and no `#`; write commas instead. `render-board.ts`
   refuses to write the board on either character, so a failed render blocks the start bundle.
   Render after the last doc edit, never before it.
5. **SOP decisions only.** `README.md` has a short `SOP decisions` table. List only the rules
   where the design makes a choice: delete strategy (D11), ownership scope (S05), outbox or
   direct job (J02), list pagination (D10, FD04), breaking contract (H06), and similar. The
   review gates check the other rules.
6. **Abuse cases.** A module that touches money, quota, participant data, permissions,
   exports, or any Tenant-owned data has an `Abuse cases` table in `README.md`. The AB4
   cross-Tenant row is required for every Tenant-owned table (S09, T10). One row per attack: case, attack, expected
   result, rule ID, and test. Each row becomes a test (T11). Write one row per race scenario,
   with its end state for every lock order.
7. **Product vocabulary** comes from `docs/product-context.md`. Do not invent domain terms. If a
   term is `PENDING` there, ask the user.
8. **Write in simplified English** (`docs/conventions/writing-standard.md`).
9. **Keep it short.** A module README over 200 lines usually holds plan content. Move task
   detail to the plan.

## When to update

| Change | Update |
|---|---|
| New module | Create the folder and the index line (`feature-design`) |
| New or changed business rule | `README.md` → Business rules, and `flow.md` if it changes a flow |
| New attack path found in review or production | `README.md` → Abuse cases, and a test (T11) |
| Migration | `data.md` |
| Endpoint added, changed, or removed | `api.md` |
| Screen, route, form, or list filter | `ui.md`: Screens, Screen flow, and the screen's `Elements` table |
| New action or role on a screen | `ui.md` → Permission matrix, and `README.md` → Actors and permissions |
| Plan finished | Change `planned (...)` to `implemented` in the same branch |

The last task of every plan that changes a module updates its docs. The code review gate checks
that docs and code agree.

## Checklist before commit

- [ ] Every file in the folder is required by the table above.
- [ ] Every item has a status.
- [ ] No DTO fields or column types are copied from code.
- [ ] Every permission key in `api.md` and `ui.md` has the form `<module>:<action>`.
- [ ] With screens: `ui.md` has a Screen flow and an `Elements` table per new or touched
      screen (the Transition note above).
- [ ] With screens: the Permission matrix has no empty cell. The Consumer rule (rule 2)
      holds.
- [ ] With screens: every new or touched `ACn` in `README.md` names its screen or `-`.
- [ ] A module with tables has the `Normalization` table in `data.md`.
- [ ] A module that used another schema as a reference has the `Reference check` table.
- [ ] `SOP decisions` lists each choice with its rule ID.
- [ ] A module that touches money, quota, participant data, permissions, exports, or
      Tenant-owned data has an `Abuse cases` table, and each row names its rule ID and test (T11).
- [ ] Links between files resolve.
