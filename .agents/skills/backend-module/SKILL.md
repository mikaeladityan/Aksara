---
name: backend-module
description: 'Scaffold a NEW backend feature module in apps/core-api/src/modules/ with every layer, permissions, audit, tests, and registration. Use when no module folder exists for the domain — "bikin modul promo", "build supplier CRUD". If the module exists, use backend-endpoint.'
---

# New Feature Module

One module = one business concept with its own lifecycle and data (usually one main table).
Test: "Does this data have its own lifecycle?" Yes → new module. No, it is an attribute of
another entity → change the existing module with `backend-endpoint`.

Before you start, read `../backend-dev-flow/SKILL.md` (preflight + rule summary) and
`../backend-dev-flow/references/rules.md`. The templates below are a complete `event_packages` example;
copy the pattern, rename, and cut what the feature does not need. `event_packages` has no
`tenant_id`: a Tenant-owned module adds it (S09) and follows
`apps/core-api/src/modules/portal/tenants/`: the gate in `access.rs`, then the lock of the `tenants` row for every write.

## Steps

### 1. Name and boundary

- Folder (ADR 0006): one identity → `modules/admin/<module>/` or `modules/portal/<module>/`;
  both identities (a domain module) → `modules/<module>/`. Never `crates/platform/`.
- Module: snake_case plural (`customers`, `quota_movements`).
- Entity: PascalCase singular (`Customer`, `QuotaMovement`).
- URL prefix: the route group of the identity (`/admin/<kebab-case-plural>`,
  `/portal/<kebab-case-plural>`; ADR 0005, 0006). A domain module has no `handlers.rs` and no `routes.rs`:
  each identity folder exposes its service.
- Permissions: `<module>:read`, `<module>:write`, `<module>:delete`.
- Write one sentence: what the module owns, and which modules it depends on. Check that the
  dependency direction creates no cycle (A03).
- Choose the delete strategy: never / hard / soft (D11).

### 2. Build in this order

Each step compiles against the previous one. Read only the template for the step you are on.

| # | File(s) | Template | Also use |
|---|---|---|---|
| 1 | `migrations/<ts>_create_<table>.{up,down}.sql` | `templates/01-migration-model.md` | `backend-database` |
| 2 | `model.rs` | `templates/01-migration-model.md` | |
| 3 | `error.rs`, `dto.rs` | `templates/02-error-dto.md` | |
| 4 | `repository.rs` | `templates/03-repository.md` | `backend-database` |
| 5 | `service.rs` | `templates/04-service.md` | |
| 6 | Permission variants | — | `rbac` |
| 7 | `handlers.rs`, `routes.rs`, `mod.rs` | `templates/05-handlers-routes-mod.md` | |
| 8 | `tests.rs`, `tests/it/<module>_http.rs` + `mod <module>_http;` in `tests/it/main.rs` | `templates/06-tests.md` | `backend-testing` |

Write the service tests (step 8, module part) together with step 5, not at the end.

### 3. Register the module (three places)

```rust
// src/modules/<admin|portal>/mod.rs; a domain module goes in src/modules/mod.rs and has no router
pub(crate) mod customers;

// src/state.rs — field + construction in AppState::new, in dependency order
pub(crate) customers: CustomerService,
let customers = CustomerService::new(db.clone());

// src/app.rs — in router(), next to the other modules of the same group
.nest("/admin", modules::admin::customers::router())
```

Missing one of these causes a 404 or a `FromRef` compile error.

### 4. Gates

1. `backend-security-review` — the gate rules of `backend-dev-flow` → Execution mode and gates apply (no user stop unless a flow §5 blocker).
2. `backend-code-review` on the new module.
3. `backend-verify` — especially: `.sqlx/` updated, `openapi.json` contains the new paths and
   schemas, retention job registered if the table uses soft delete.

## Module checklist

- [ ] `mod.rs` has a `//!` doc (owns / depends on) and re-exports only what is used (A01).
- [ ] No `use crate::modules::<other>::repository|model` anywhere (A02).
- [ ] Handlers: `actor.require(..)?` first, then one service call, no business logic (S01, A04).
- [ ] Service: no `axum` import; every mutation in a transaction with an audit entry (A04, D03, S02).
- [ ] Every `pub` service method has a `///` doc that names its error cases (G14).
- [ ] Responses use DTOs only; request DTOs have `deny_unknown_fields` + `Validate` (H02, H04).
- [ ] Unique / FK / check violations map to business variants (E03).
- [ ] Every handler has `#[utoipa::path]` with `security` and all error responses (H01).
- [ ] Indexes for every FK and list/filter column; partial indexes if soft delete (D02, D11).
- [ ] Tests: each service method success + each error; HTTP success, 401, 403 (with `app.admin_token(..)`, a non-system actor; none for an authenticated-only endpoint), one 4xx (T01, T02).
- [ ] Tenant-owned tables carry `tenant_id NOT NULL` and every query filters by the actor's Tenant (S09, D13); cross-Tenant reads return 404 with a test (T10).
- [ ] Money, quota, and status paths: server-computed fields (S10), `Idempotency-Key` (S11), race and idempotency tests (T07, T08).
