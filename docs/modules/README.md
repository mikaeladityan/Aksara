# Module Docs

One folder per module: `docs/modules/<module>/`. The templates and rules are in the
`module-documentation` skill.

| File | Holds |
|---|---|
| `README.md` | PRD-lite: purpose, actors and permissions, scope, business rules, acceptance criteria, abuse cases |
| `data.md` | Tables, constraints, indexes, delete strategy |
| `flow.md` | State machines and sequences |
| `api.md` | Endpoints, permissions, error codes |
| `ui.md` | Screens, list state, forms, states |

- A backend-only module has no `ui.md`. A module without its own table has no `data.md`.
- Every row has a status: `planned` or `implemented`. The code, the migrations, and `openapi.json`
  win over a doc that disagrees; fix the doc in the same change.
- A folder of one identity has its prefix: `admin-auth` is `apps/core-api/src/modules/admin/auth/`
  and `apps/admin-web/src/lib/features/auth/` (ADR 0006, ADR 0007).

| Module | Identity | Status |
|---|---|---|
| [admin-auth](admin-auth/README.md) | Admin | API sign-in and sessions implemented; MFA and web planned |
| [admin-accounts](admin-accounts/README.md) | Admin | API implemented; web planned |
| [portal-auth](portal-auth/README.md) | Portal | implemented |
| [lembaga](lembaga/README.md) | Portal | stage 1 implemented; MFA (2) and logo (3) planned |
