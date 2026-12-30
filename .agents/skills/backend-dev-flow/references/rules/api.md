# Rules H — HTTP and API Contract

The API contract flows one way: Rust DTO → `utoipa` → `apps/core-api/openapi.json` →
`packages/api-client` → Svelte. Anything missing from the OpenAPI document does not exist
for the frontend.

## H01 — Every handler is documented

```rust
#[utoipa::path(
    post, path = "", tag = TAG,
    request_body = EventPackageRequest,
    security(("bearer" = [])),
    responses(
        (status = 201, body = EventPackageDto),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "code is already used"),
        (status = 422, body = ErrorBody, description = "Validation failed"),
    ),
)]
```

- `path` is relative to the `nest` prefix in `app.rs`: `""`, `"/{id}"`, `"/{id}/cancel"`.
- Axum 0.8 path syntax is `{id}`, not `:id`.
- List every error status the handler can produce. The frontend generates its error types from this.
- Handlers are registered through `routes!(...)`; one `routes!` per distinct path.

## H02 — Validated, strict request bodies

```rust
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EventPackageRequest {
    #[validate(length(min = 1, max = 64))]
    pub code: String,
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    #[validate(range(min = 0))]
    pub price: i64,
}
```

- Handlers take `ValidatedJson<T>`, never `Json<T>` for input. Validation runs before the handler.
- `deny_unknown_fields` turns a misspelled field into a 400 instead of a silently ignored value.
- No implicit coercion: the JSON type must match (`"price": "1000"` is rejected for `i64`).
- Business rules that need the database (uniqueness, state transitions) belong in the service,
  not in `#[validate]`.
- The body extractor is always the last handler argument.

## H03 — Typed path and query

```rust
ValidatedPath(id): ValidatedPath<Uuid>              // malformed UUID → 400 bad_request, ErrorBody
ValidatedQuery(query): ValidatedQuery<ListEventPackagesQuery>
```

Never use axum's `Path` or `Query` directly: their rejection is plain text with the raw serde
message, outside `ErrorBody` (`errors.md` → `crates/platform/src/extract.rs`).

Query structs derive `Deserialize + IntoParams + Validate` with
`#[into_params(parameter_in = Query)]` and use `Option<T>` for optional filters. Put range rules
in `#[validate]` so the 422 names the field.

## H04 — DTOs only

Responses are `dto.rs` types built with `From<Model>`. A model contains columns the client
must not see and ties the contract to the table layout. Because `model.rs` is
`pub(super)`, the compiler blocks most leaks.

Response DTO conventions:
- Timestamps serialize as RFC 3339 (`#[serde(with = "time::serde::rfc3339")]`).
- Field names are `snake_case` (the Rust default). Do not rename to camelCase per field.
- Lists return `CursorPage<T>` (`platform::pagination`): `{ items: [...], next_cursor: string | null }`,
  never a bare array. `next_cursor` is opaque; clients pass it back unchanged.

## H05 — Status codes

| Situation | Status |
|---|---|
| Read, update, domain action that returns the entity | 200 |
| Create | 201 + the created DTO |
| Accepted for background processing | 202 + job id |
| Delete, or action with no body | 204 |
| Malformed JSON, unknown field, bad path/query type (`Validated*` extractors) | 400 `bad_request`, fixed message |
| A one-time link is unknown, used, or expired; one answer for every cause | 400 `invalid_link` |
| No or invalid token | 401 `unauthorized` |
| Login failed; one answer for every cause (S15) | 401 `invalid_credentials` |
| Portal access token past its `exp` (the BFF refreshes) | 401 `token_expired` |
| Session ended by a sign-in elsewhere / for any other cause | 401 `session_replaced` / `session_ended` |
| Missing permission or not owner | 403 `forbidden` |
| The Account must change its password first | 403 `password_change_required` |
| Entity missing | 404 `not_found` |
| Wrong HTTP method on a known path | 405 `method_not_allowed` |
| Uniqueness or state conflict | 409 `conflict` |
| Conditional UPDATE matched no row (D12) / old `version` (D12) | 409 `invalid_state` / `stale_version` |
| Same `Idempotency-Key` while the first request runs (S11) | 409 `idempotency_in_progress` |
| Previous-generation refresh token inside the grace window | 409 `refresh_retry` |
| Body over the body limit (`RequestBodyLimitLayer`, `DefaultBodyLimit`) | 413 `payload_too_large` |
| Field validation failed | 422 `validation_failed` with `details: [{path, code, message}]`, at most 50, never the submitted value |
| Same `Idempotency-Key` with a different body (S11) | 422 `idempotency_key_reused` |
| Rate limit or account lock (S15) | 429 `rate_limited` with `Retry-After` |
| A module refusal with its own code (`AppError::Coded`, for example 403 `permission_not_held`) | the module's status and code, optional `details` |
| Unexpected failure | 500 `internal`, generic message |
| A dependency failed the readiness check | 503 `service_unavailable` |
| Request ran longer than `REQUEST_TIMEOUT` (timeout middleware in `app.rs`) | 504 `timeout` |

The rows match `AppError::status_and_code` in `crates/platform/src/error.rs`. A new variant adds its row.

The error body is always `ErrorBody { code, message, details? }`, also for a timeout, a panic,
and an oversized body. The frontend switches on `code`.

## H06 — Breaking changes

Breaking: remove or rename a response field, add a required request field, change a type,
change a path or method, change the meaning of a status code.
- Tell the user before you make a breaking change.
- Run `bun turbo run check --filter=...core-api` and fix every web app in the same change.
- Safe: add a response field, add an optional request field, add an endpoint.

## H07 — Commit the contract

Run `bun turbo run openapi --filter=core-api` and commit `apps/core-api/openapi.json` together with the
code that changed it. Review the diff: it must contain only the intended changes.

## H08 — The contract names the key

```rust
#[utoipa::path(
    post, path = "/accounts",
    extensions(("x-permission" = json!("admin_accounts:write"))),
    // responses, security, ...
)]
```

The value equals the key of the `require` call. An options endpoint uses `x-reference` with the name of the
reference. A self-service operation (S01 exception) uses `x-permission` with `"authenticated"`. The client
build turns both into a typed map (`rbac`).

## URL conventions

- Prefix: every route sits in the group of its identity, `/admin/<kebab-case-plural>` or
  `/portal/<kebab-case-plural>` (`/portal/quota-movements`). A domain module has no route of its own:
  each identity folder exposes it (ADR 0006).
- Collection: `GET ""`, `POST ""`. Item: `GET/PUT/PATCH/DELETE "/{id}"`.
- Domain action: `POST "/{id}/<verb>"` (`/cancel`, `/approve`). Prefer an action endpoint over
  `PATCH { "status": ... }` so the service owns the transition rules.
- Nested only one level, and only for ownership: `/orders/{id}/lines`.
