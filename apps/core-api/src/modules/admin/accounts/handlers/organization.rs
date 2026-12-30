//! The organization chart endpoint.

use axum::{Json, extract::State};

use super::TAG;
use crate::{
    modules::admin::accounts::{dto::AdminOrganization, service::AdminAccountsService},
    permission::{Actor, Permission},
};
use platform::error::{AppError, ErrorBody};

/// Every Division with its Roles and their Account counts.
#[utoipa::path(
    get, path = "/organization", tag = TAG, operation_id = "admin_get_organization",
    security(("bearer" = [])),
    extensions(("x-permission" = json!("admin_org:read"))),
    responses(
        (status = 200, body = AdminOrganization),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "Missing `admin_org:read`, or `password_change_required`"),
        (status = 504, body = ErrorBody, description = "`timeout`"),
    ),
)]
pub(in crate::modules::admin::accounts) async fn get_organization(
    actor: Actor,
    State(service): State<AdminAccountsService>,
) -> Result<Json<AdminOrganization>, AppError> {
    actor.require(Permission::AdminOrgRead)?;
    Ok(Json(service.organization().await?.into()))
}
