//! Position endpoints.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use super::TAG;
use crate::{
    modules::admin::accounts::{
        dto::{
            AdminCreatePositionRequest, AdminPositionDto, AdminPositionList,
            AdminPositionOrderRequest, AdminUpdatePositionRequest,
        },
        service::{AdminAccountsService, NewPosition, PositionChange},
    },
    permission::{Actor, Permission},
};
use platform::{
    ValidatedJson, ValidatedPath,
    error::{AppError, ErrorBody},
};

/// Every Position by rank, the system one last, with the number of Roles.
#[utoipa::path(
    get, path = "/positions", tag = TAG, operation_id = "admin_list_positions",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:read"))),
    responses(
        (status = 200, body = AdminPositionList),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:read`, or `password_change_required`"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn list_positions(
    actor: Actor,
    State(service): State<AdminAccountsService>,
) -> Result<Json<AdminPositionList>, AppError> {
    actor.require(Permission::AdminOrgRead)?;
    Ok(Json(service.list_positions().await?.into()))
}

/// Create a Position at the last rank.
#[utoipa::path(
    post, path = "/positions", tag = TAG, operation_id = "admin_create_position",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    request_body = AdminCreatePositionRequest,
    responses(
        (status = 201, body = AdminPositionDto),
        (status = 400, body = ErrorBody, description = "Malformed body"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 409, body = ErrorBody, description = "`name_taken` or `limit_reached`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn create_position(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedJson(input): ValidatedJson<AdminCreatePositionRequest>,
) -> Result<(StatusCode, Json<AdminPositionDto>), AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let input = NewPosition {
        name: &input.name,
        is_cross_division: input.is_cross_division,
    };
    let row = service.create_position(&actor, input).await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

/// Edit the name and "Lintas divisi" of a Position.
#[utoipa::path(
    patch, path = "/positions/{id}", tag = TAG, operation_id = "admin_update_position",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    params(("id" = Uuid, Path, description = "Position id")),
    request_body = AdminUpdatePositionRequest,
    responses(
        (status = 200, body = AdminPositionDto),
        (status = 400, body = ErrorBody, description = "Malformed id or body"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`name_taken`, `system_record`, or `stale_version`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn update_position(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminUpdatePositionRequest>,
) -> Result<Json<AdminPositionDto>, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let change = PositionChange {
        version: input.version,
        name: input.name.as_deref(),
        is_cross_division: input.is_cross_division,
    };
    let row = service.update_position(&actor, id, change).await?;
    Ok(Json(row.into()))
}

/// Rank the normal Positions in the order of the list.
#[utoipa::path(
    put, path = "/positions/order", tag = TAG, operation_id = "admin_set_position_order",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    request_body = AdminPositionOrderRequest,
    responses(
        (status = 200, body = AdminPositionList),
        (status = 400, body = ErrorBody, description = "Malformed body"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 409, body = ErrorBody, description = "`order_stale`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn set_position_order(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedJson(input): ValidatedJson<AdminPositionOrderRequest>,
) -> Result<Json<AdminPositionList>, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let order: Vec<(Uuid, i32)> = input.positions.iter().map(|p| (p.id, p.version)).collect();
    let rows = service.set_position_order(&actor, &order).await?;
    Ok(Json(rows.into()))
}

/// Delete a Position that no Role uses and close the gap of its rank.
#[utoipa::path(
    delete, path = "/positions/{id}", tag = TAG, operation_id = "admin_delete_position",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    params(("id" = Uuid, Path, description = "Position id")),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`in_use` or `system_record`"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn delete_position(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    service.delete_position(&actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
