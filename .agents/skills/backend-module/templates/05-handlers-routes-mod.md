# Template 05 — `handlers.rs`, `routes.rs`, `mod.rs`

Add the permission variants first (`rbac`): `EventPackagesRead`, `EventPackagesWrite`, `EventPackagesDelete`.

## `handlers.rs`

Shape of every protected handler: `actor.require(..)?` → one service call → response (S01, A04).

```rust
use axum::{
    Json,
    extract::State,
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    dto::{ListEventPackagesQuery, EventPackageDto, EventPackageRequest},
    service::EventPackageService,
};
use crate::permission::{Actor, Permission};
use platform::{
    ValidatedJson, ValidatedPath, ValidatedQuery,
    error::{AppError, ErrorBody},
    pagination::CursorPage,
};

pub(super) const TAG: &str = "event_packages";

/// List active event_packages, newest first.
#[utoipa::path(
    get, path = "", tag = TAG,
    params(ListEventPackagesQuery),
    security(("bearer" = [])),
    responses(
        (status = 200, body = CursorPage<EventPackageDto>),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
)]
pub(super) async fn list(
    actor: Actor,
    State(svc): State<EventPackageService>,
    ValidatedQuery(query): ValidatedQuery<ListEventPackagesQuery>,
) -> Result<Json<CursorPage<EventPackageDto>>, AppError> {
    actor.require(Permission::EventPackagesRead)?;
    Ok(Json(svc.list(query).await?))
}

/// Get one package.
#[utoipa::path(
    get, path = "/{id}", tag = TAG,
    params(("id" = Uuid, Path, description = "Package id")),
    security(("bearer" = [])),
    responses(
        (status = 200, body = EventPackageDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
    ),
)]
pub(super) async fn get_by_id(
    actor: Actor,
    State(svc): State<EventPackageService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<Json<EventPackageDto>, AppError> {
    actor.require(Permission::EventPackagesRead)?;
    Ok(Json(svc.get(id).await?))
}

/// Create a package.
#[utoipa::path(
    post, path = "", tag = TAG,
    request_body = EventPackageRequest,
    security(("bearer" = [])),
    responses(
        (status = 201, body = EventPackageDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "code is already used"),
        (status = 422, body = ErrorBody, description = "Validation failed"),
    ),
)]
pub(super) async fn create(
    actor: Actor,
    State(svc): State<EventPackageService>,
    ValidatedJson(input): ValidatedJson<EventPackageRequest>, // body extractor is always last
) -> Result<(StatusCode, Json<EventPackageDto>), AppError> {
    actor.require(Permission::EventPackagesWrite)?;
    let package = svc.create(&actor, input).await?;
    Ok((StatusCode::CREATED, Json(package)))
}

/// Replace all editable fields of a package.
#[utoipa::path(
    put, path = "/{id}", tag = TAG,
    params(("id" = Uuid, Path, description = "Package id")),
    request_body = EventPackageRequest,
    security(("bearer" = [])),
    responses(
        (status = 200, body = EventPackageDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
)]
pub(super) async fn replace(
    actor: Actor,
    State(svc): State<EventPackageService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<EventPackageRequest>,
) -> Result<Json<EventPackageDto>, AppError> {
    actor.require(Permission::EventPackagesWrite)?;
    Ok(Json(svc.replace(&actor, id, input).await?))
}

/// Delete a package (soft delete).
#[utoipa::path(
    delete, path = "/{id}", tag = TAG,
    params(("id" = Uuid, Path, description = "Package id")),
    security(("bearer" = [])),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
    ),
)]
pub(super) async fn delete(
    actor: Actor,
    State(svc): State<EventPackageService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    actor.require(Permission::EventPackagesDelete)?;
    svc.delete(&actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
```

## `routes.rs`

```rust
use utoipa_axum::{router::OpenApiRouter, routes};

use super::handlers;
use crate::state::AppState;

/// One `routes!` per distinct path. All handlers inside one `routes!` share the same `path`.
pub(crate) fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::list, handlers::create))
        .routes(routes!(handlers::get_by_id, handlers::replace, handlers::delete))
}
```

## `mod.rs`

```rust
//! EventPackages: the catalog of sellable items (code, name, price).
//! Owns tables: event_packages, event_packages_deleted. Depends on: no other module.

mod dto;
mod error;
mod handlers;
mod model;
mod repository;
mod routes;
mod service;
#[cfg(test)]
mod tests;

// Public API of the module. Add a re-export only when another module uses it (A01);
// an unused re-export fails `clippy -D warnings`.
pub(crate) use routes::router;
pub(crate) use service::EventPackageService;
```
