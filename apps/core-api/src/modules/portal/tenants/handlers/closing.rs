//! Thin handlers of the close and the reopen (A04). The close takes its Lembaga from the session; the
//! reopen names one of the own memberships, because a closed Lembaga is never the active one.

use axum::{extract::State, http::StatusCode};
use uuid::Uuid;

use super::{
    super::{
        dto::TenantCloseRequest,
        service::{Member, PortalTenantsService},
    },
    TAG,
};
use crate::{modules::portal::auth::PortalSession, permission::Permission};
use platform::{
    ValidatedJson, ValidatedPath,
    error::{AppError, ErrorBody},
};

/// Close the active Lembaga. Every Pemilik gets a mail.
#[utoipa::path(
    post, path = "/tenant/close", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("tenants:close"))),
    params(("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse.")),
    request_body = TenantCloseRequest,
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 409, body = ErrorBody, description = "`no_active_tenant` or `tenant_changed`"),
        (status = 422, body = ErrorBody, description = "Validation failed, or `name_mismatch`"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_close_tenant(
    member: Member,
    State(service): State<PortalTenantsService>,
    ValidatedJson(input): ValidatedJson<TenantCloseRequest>,
) -> Result<StatusCode, AppError> {
    member.actor.require(Permission::TenantsClose)?;
    service.close(&member, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Reopen a closed Lembaga, up to 30 days after the close. It does not become active.
// S01: the key `tenants:close` belongs to the Lembaga of the path, not to the session, so the service
// checks the role of the caller in it.
#[utoipa::path(
    post, path = "/me/tenants/{id}/reopen", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(("id" = Uuid, Path, description = "Lembaga id")),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 409, body = ErrorBody, description = "`invalid_state`"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_reopen_tenant(
    session: PortalSession,
    State(service): State<PortalTenantsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    service.reopen(&session, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
