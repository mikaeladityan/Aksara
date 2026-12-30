---
name: backend-endpoint
description: 'Add or change an endpoint in an EXISTING backend module: route, filter, sort, DTO field, domain action, status code, any API contract change. Use for "add an endpoint", "tambah field di response", "endpoint approve/cancel". If the module does not exist, use backend-module.'
---

# Add or Change an Endpoint

An endpoint is a contract with the frontend. Every change flows into `openapi.json` →
`packages/api-client` → Svelte. Treat a DTO change as a public API change.

Rules: H01–H08 (`../backend-dev-flow/references/rules/api.md`), S01. Full code of every layer:
`../backend-module/templates/`.

| Reference | Read when |
|---|---|
| `references/domain-action-example.md` | You add a domain action with a state transition (`POST /{id}/cancel`) |

## Steps

### 1. Write the contract first

Before you touch code, write down:
- method and path relative to the module prefix (`POST /{id}/cancel`);
- path params, query params, body, and their validation rules. Check a trimmed field's length
  after the trim. Give the raw DTO validator a wider bound;
- success status and response DTO;
- every error status, with the `XxxError` variant that causes it;
- the key it requires, or the reference for an options endpoint (`rbac` §1–§3).

Use the URL and status conventions in `../backend-dev-flow/references/rules/api.md` (H05 and "URL conventions"). Prefer a
domain action (`POST /{id}/approve`) over `PATCH { "status": ... }`.

### 2. Breaking change?

Breaking: remove or rename a response field, add a required request field, change a type,
path, or method, or change the meaning of a status code (H06).
- Breaking → tell the user before you implement, and search `apps/` and `packages/` for uses.
- Safe → add a response field, add an optional request field, add an endpoint.

### 3. Change from the inside out

The compiler then guides each next step.

1. **Migration** if a column or table is needed → `backend-database`.
2. **`model.rs` + `repository.rs`** → new query, or the new column in every `SELECT`/`RETURNING`
   that maps to the model.
3. **`error.rs`** → variant for each new business failure + its `AppError` mapping.
4. **`dto.rs`** → request (`Deserialize + Validate + ToSchema`, `deny_unknown_fields`) and
   response (`Serialize + ToSchema`). Document fields with `///`.
5. **`service.rs`** → method with the business rule; a transaction plus audit entry if it writes.
6. **Permission** → new variant only if no existing one fits → `rbac`.
7. **`handlers.rs`** → `actor.require(..)?`, one service call, full `#[utoipa::path]`.
8. **`routes.rs`** → add to the `routes!` with the same path, or a new `routes!` for a new path.

### 4. `#[utoipa::path]` mistakes to avoid

- `path` is relative to the `nest` prefix: `""`, `"/{id}"`, `"/{id}/cancel"`.
- Axum 0.8 uses `{id}`, not `:id`.
- `security(("bearer" = []))` and `x-permission` (H08) on every protected endpoint.
- List 401, 403, and every 4xx the handler can return, each with `body = ErrorBody`.
- Query struct → `params(XxxQuery)` with `#[derive(IntoParams)] #[into_params(parameter_in = Query)]`.
- All handlers in one `routes!(...)` share one `path`.
- The body extractor (`ValidatedJson`) is the last handler argument.
- Schema names and `operationId`s are global in `openapi.json`. A DTO or handler name that
  another module also uses (`LoginRequest`, `login`) gets an identity prefix: `PortalLoginRequest`
  or `#[schema(as = ...)]`, and `operation_id = "portal_login"` (ADR 0006).
- After a DTO or handler doc comment changes, regenerate `openapi.json` in the same commit.
- S11 endpoints (money, quota, external side effect) declare the key:
  `params(("Idempotency-Key" = Uuid, Header, description = "One key per form submission (S11)"))`,
  and list 409 `idempotency_in_progress` and 422 `idempotency_key_reused` responses. The
  generated `api-client` then types the header for `frontend-api-client` (FS10).

### 5. Example — domain action with a state transition

`POST /orders/{id}/cancel` with a row lock, transition check, and audit entry:
`references/domain-action-example.md`.

### 6. Example — filter and sort on a list

Optional filters with a fixed shape use `($n::type IS NULL OR col = $n)` in `query_as!`.
Many optional filters or a user-chosen sort use `QueryBuilder` with an enum sort whitelist
(D05). Patterns: `../backend-database/references/queries.md`. A list reads in
`platform::db::begin_list_read`, runs the hybrid search for `q`, and documents 504 `timeout`
(D10 → List cost, ADR 0011).

### 7. Tests and gates

- Service test: success + each new error variant (T01).
- HTTP test: success, 401, 403, and the main 4xx (T02), with `app.admin_token(..)` for a non-system actor. An authenticated-only endpoint has 401 and own-row scope, no 403 (`backend-auth` checklist C).
- Standard/Full path → `backend-security-review`, then `backend-code-review` (gate rules in
  `backend-dev-flow` → Execution mode and gates). Fast path (`backend-dev-flow` §1): no gates.
- Always → `backend-verify`, including `openapi.json` regeneration and
  `bun turbo run check --filter=...core-api` so frontend breakage shows up now.
