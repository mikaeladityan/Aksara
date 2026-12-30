//! Division endpoints.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use super::TAG;
use crate::{
    modules::admin::accounts::{
        dto::{
            AdminCreateDivisionRequest, AdminDivisionDto, AdminReasonRequest,
            AdminUpdateDivisionRequest,
        },
        service::{AdminAccountsService, DivisionChange, Visibility},
    },
    permission::{Actor, Permission},
};
use platform::{
    ValidatedJson, ValidatedPath,
    error::{AppError, ErrorBody},
};

/// Create a Division, at the top or below a parent.
#[utoipa::path(
    post, path = "/divisions", tag = TAG, operation_id = "admin_create_division",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    request_body = AdminCreateDivisionRequest,
    responses(
        (status = 201, body = AdminDivisionDto),
        (status = 400, body = ErrorBody, description = "Malformed body"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody, description = "Unknown parent"),
        (status = 409, body = ErrorBody, description = "`name_taken`, `inactive`, `limit_reached`, or `system_record`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn create_division(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedJson(input): ValidatedJson<AdminCreateDivisionRequest>,
) -> Result<(StatusCode, Json<AdminDivisionDto>), AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let row = service
        .create_division(&actor, &input.name, input.parent_id)
        .await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}

/// Rename or move a Division.
#[utoipa::path(
    patch, path = "/divisions/{id}", tag = TAG, operation_id = "admin_update_division",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    params(("id" = Uuid, Path, description = "Division id")),
    request_body = AdminUpdateDivisionRequest,
    responses(
        (status = 200, body = AdminDivisionDto),
        (status = 400, body = ErrorBody, description = "Malformed id or body"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody, description = "Unknown Division or parent"),
        (status = 409, body = ErrorBody, description = "`stale_version`, `division_cycle`, `name_taken`, `inactive`, `limit_reached`, or `system_record`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn update_division(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminUpdateDivisionRequest>,
) -> Result<Json<AdminDivisionDto>, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let change = DivisionChange {
        version: input.version,
        name: input.name.as_deref(),
        parent_id: input.parent_id,
    };
    let row = service.update_division(&actor, id, change).await?;
    Ok(Json(row.into()))
}

/// Hide a Division, with a reason.
#[utoipa::path(
    post, path = "/divisions/{id}/hide", tag = TAG, operation_id = "admin_hide_division",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    params(("id" = Uuid, Path, description = "Division id")),
    request_body = AdminReasonRequest,
    responses(
        (status = 200, body = AdminDivisionDto),
        (status = 400, body = ErrorBody, description = "Malformed id or body"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`has_children`, `has_accounts`, `invalid_state`, or `system_record`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn hide_division(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminReasonRequest>,
) -> Result<Json<AdminDivisionDto>, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let row = service
        .set_division_visibility(&actor, id, Visibility::Hidden, &input.reason)
        .await?;
    Ok(Json(row.into()))
}

/// Show a hidden Division again, with a reason.
#[utoipa::path(
    post, path = "/divisions/{id}/show", tag = TAG, operation_id = "admin_show_division",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    params(("id" = Uuid, Path, description = "Division id")),
    request_body = AdminReasonRequest,
    responses(
        (status = 200, body = AdminDivisionDto),
        (status = 400, body = ErrorBody, description = "Malformed id or body"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`inactive` (the parent is hidden), `invalid_state`, or `system_record`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn show_division(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminReasonRequest>,
) -> Result<Json<AdminDivisionDto>, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let row = service
        .set_division_visibility(&actor, id, Visibility::Shown, &input.reason)
        .await?;
    Ok(Json(row.into()))
}

/// Delete a Division without a sub-Division and without a Role.
#[utoipa::path(
    delete, path = "/divisions/{id}", tag = TAG, operation_id = "admin_delete_division",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    params(("id" = Uuid, Path, description = "Division id")),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`in_use` or `system_record`"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn delete_division(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    service.delete_division(&actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
