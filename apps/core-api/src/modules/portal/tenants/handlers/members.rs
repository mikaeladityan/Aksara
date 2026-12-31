//! Thin handlers of the member routes (A04). Each one takes its Lembaga from the session (`Member`).

use axum::{Json, extract::State, http::StatusCode};
use uuid::Uuid;

use super::{
    super::{
        dto::{
            TenantMemberDto, TenantMemberListQuery, TenantMemberRolesRequest, TenantReasonRequest,
        },
        service::{Member, PortalTenantsService},
    },
    TAG,
};
use crate::permission::Permission;
use platform::{
    ValidatedJson, ValidatedPath, ValidatedQuery,
    error::{AppError, ErrorBody},
    pagination::CursorPage,
};

/// The members of the active Lembaga, one page at a time.
#[utoipa::path(
    get, path = "/tenant/members", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("members:read"))),
    params(
        TenantMemberListQuery,
        ("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse."),
    ),
    responses(
        (status = 200, body = CursorPage<TenantMemberDto>),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 409, body = ErrorBody, description = "`no_active_tenant` or `tenant_changed`"),
        (status = 422, body = ErrorBody),
        (status = 504, body = ErrorBody, description = "`timeout`"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_list_members(
    member: Member,
    State(service): State<PortalTenantsService>,
    ValidatedQuery(query): ValidatedQuery<TenantMemberListQuery>,
) -> Result<Json<CursorPage<TenantMemberDto>>, AppError> {
    member.actor.require(Permission::MembersRead)?;
    Ok(Json(service.list_members(&member, query).await?))
}

/// Replace the roles of a member. A role Pemilik or Admin Lembaga needs `members:admin` (BR5).
#[utoipa::path(
    put, path = "/tenant/members/{id}/roles", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("members:write"))),
    params(
        ("id" = Uuid, Path, description = "Member id"),
        ("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse."),
    ),
    request_body = TenantMemberRolesRequest,
    responses(
        (status = 200, body = TenantMemberDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member` or `not_found`"),
        (status = 409, body = ErrorBody, description = "`last_owner`, `owner_limit`, `stale_version`, `no_active_tenant`, or `tenant_changed`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_change_member_roles(
    member: Member,
    State(service): State<PortalTenantsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<TenantMemberRolesRequest>,
) -> Result<Json<TenantMemberDto>, AppError> {
    member.actor.require(Permission::MembersWrite)?;
    Ok(Json(service.change_roles(&member, id, input).await?))
}

/// Remove a member, with a reason.
#[utoipa::path(
    post, path = "/tenant/members/{id}/remove", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("members:write"))),
    params(
        ("id" = Uuid, Path, description = "Member id"),
        ("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse."),
    ),
    request_body = TenantReasonRequest,
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member` or `not_found`"),
        (status = 409, body = ErrorBody, description = "`last_owner`, `own_membership`, `no_active_tenant`, or `tenant_changed`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_remove_member(
    member: Member,
    State(service): State<PortalTenantsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
    ValidatedJson(input): ValidatedJson<TenantReasonRequest>,
) -> Result<StatusCode, AppError> {
    member.actor.require(Permission::MembersWrite)?;
    service.remove(&member, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Leave the active Lembaga. Any member.
#[utoipa::path(
    post, path = "/tenant/leave", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse.")),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 409, body = ErrorBody, description = "`last_owner`, `no_active_tenant`, or `tenant_changed`"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_leave_tenant(
    member: Member,
    State(service): State<PortalTenantsService>,
) -> Result<StatusCode, AppError> {
    service.leave(&member).await?;
    Ok(StatusCode::NO_CONTENT)
}
