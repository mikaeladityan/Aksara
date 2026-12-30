//! Role endpoints, and the permission registry that the key editor reads.

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use super::TAG;
use crate::{
    modules::admin::accounts::{
        dto::{
            AdminCreateRoleRequest, AdminPermissionRegistry, AdminRoleDetailDto,
            AdminSetPermissionsRequest,
        },
        service::AdminAccountsService,
    },
    permission::{Actor, Permission},
};
use platform::{
    ValidatedJson, ValidatedPath,
    error::{AppError, ErrorBody},
};

/// One Role with its Division, its Position, its keys, and the number of Accounts on it.
#[utoipa::path(
    get, path = "/roles/{id}", tag = TAG, operation_id = "admin_get_role",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:read"))),
    params(("id" = Uuid, Path, description = "Role id")),
    responses(
        (status = 200, body = AdminRoleDetailDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:read`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn get_role(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<Json<AdminRoleDetailDto>, AppError> {
    actor.require(Permission::AdminOrgRead)?;
    Ok(Json(service.role(id).await?.into()))
}

/// Replace the key set of a Role, with a reason (OR6).
#[utoipa::path(
    put, path = "/roles/{id}/permissions", tag = TAG, operation_id = "admin_set_role_permissions",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    params(("id" = Uuid, Path, description = "Role id")),
    request_body = AdminSetPermissionsRequest,
    responses(
        (status = 200, body = AdminRoleDetailDto),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, `permission_not_held`, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`system_record`, or `stale_version` when `version` is not the stored one"),
        (status = 422, body = ErrorBody, description = "Field errors, `unknown_key`, or `missing_prerequisite`"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn set_role_permissions(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<AdminSetPermissionsRequest>,
) -> Result<Json<AdminRoleDetailDto>, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let detail = service
        .set_role_permissions(
            &actor,
            (id, input.version),
            &input.permissions,
            &input.reason,
        )
        .await?;
    Ok(Json(detail.into()))
}

/// The registry: every key, grouped by module prefix.
#[utoipa::path(
    get, path = "/permissions", tag = TAG, operation_id = "admin_list_permissions",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:read"))),
    responses(
        (status = 200, body = AdminPermissionRegistry),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:read`, or `password_change_required`"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn list_permissions(
    actor: Actor,
) -> Result<Json<AdminPermissionRegistry>, AppError> {
    actor.require(Permission::AdminOrgRead)?;
    Ok(Json(AdminPermissionRegistry::current()))
}

/// Create the Role of a Division and a Position. It starts with no key (OR5).
#[utoipa::path(
    post, path = "/roles", tag = TAG, operation_id = "admin_create_role",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    request_body = AdminCreateRoleRequest,
    responses(
        (status = 201, body = AdminRoleDetailDto),
        (status = 400, body = ErrorBody, description = "Malformed body"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, or `password_change_required`"),
        (status = 404, body = ErrorBody, description = "Unknown Division or Position"),
        (status = 409, body = ErrorBody, description = "`role_exists`, `inactive`, `limit_reached`, or `system_record`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::admin::accounts) async fn create_role(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedJson(input): ValidatedJson<AdminCreateRoleRequest>,
) -> Result<(StatusCode, Json<AdminRoleDetailDto>), AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    let detail = service
        .create_role(&actor, input.division_id, input.position_id)
        .await?;
    Ok((StatusCode::CREATED, Json(detail.into())))
}

/// Delete a Role that no Account holds (OR4).
#[utoipa::path(
    delete, path = "/roles/{id}", tag = TAG, operation_id = "admin_delete_role",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:write"))),
    params(("id" = Uuid, Path, description = "Role id")),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody, description = "Malformed id"),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:write`, `permission_not_held` for a key of the Role, or `password_change_required`"),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`in_use` or `system_record`"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn delete_role(
    actor: Actor,
    State(service): State<AdminAccountsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    actor.require(Permission::AdminOrgWrite)?;
    service.delete_role(&actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
