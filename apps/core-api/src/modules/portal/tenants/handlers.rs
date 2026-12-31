//! Thin handlers (A04). The routes under `/portal/me` and `/portal/tenants` use the S01 exception,
//! authenticated-only: they touch the rows of the caller only. A tenant route takes its Lembaga from the
//! session (`Member`), never from the request.

pub(super) mod closing;
pub(super) mod invitations;
pub(super) mod members;

use axum::{Json, extract::State, http::StatusCode};

use super::{
    dto::{
        CreateTenantRequest, MyTenantList, RegionOptionDto, RegionOptionList, RegionQuery,
        SwitchTenantRequest, TenantDto, UpdateTenantRequest,
    },
    regions,
    service::{Member, PortalTenantsService},
};
use crate::{modules::portal::auth::PortalSession, permission::Permission};
use platform::{
    IdempotencyKey, ValidatedJson, ValidatedQuery,
    error::{AppError, ErrorBody},
    options::MAX_OPTIONS,
};

pub(super) const TAG: &str = "portal-tenants";

/// Create a Lembaga. The caller becomes its Pemilik and it becomes active.
// S01 exception, authenticated-only: writes only the rows of the caller.
#[utoipa::path(
    post, path = "/tenants", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(("idempotency-key" = Uuid, Header, description = "One key per form instance (S11).")),
    request_body = CreateTenantRequest,
    responses(
        (status = 201, body = TenantDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`owner_limit`, or `idempotency_in_progress`"),
        (status = 422, body = ErrorBody, description = "Validation failed, or `idempotency_key_reused`"),
    ),
)]
pub(super) async fn portal_create_tenant(
    session: PortalSession,
    State(service): State<PortalTenantsService>,
    IdempotencyKey(key): IdempotencyKey,
    ValidatedJson(input): ValidatedJson<CreateTenantRequest>,
) -> Result<(StatusCode, Json<TenantDto>), AppError> {
    let tenant = service.create(&session, key, input).await?;
    Ok((StatusCode::CREATED, Json(tenant)))
}

/// The own Lembaga and the active one.
// S01 exception, authenticated-only: reads only the memberships of the caller.
#[utoipa::path(
    get, path = "/me/tenants", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    responses((status = 200, body = MyTenantList), (status = 401, body = ErrorBody)),
)]
pub(super) async fn portal_my_tenants(
    session: PortalSession,
    State(service): State<PortalTenantsService>,
) -> Result<Json<MyTenantList>, AppError> {
    Ok(Json(service.list_own(&session).await?))
}

/// Switch the active Lembaga. The one request that names a Lembaga; the service checks the membership.
// S01 exception, authenticated-only: writes only the session and the account of the caller.
#[utoipa::path(
    put, path = "/me/active-tenant", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    request_body = SwitchTenantRequest,
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(super) async fn portal_switch_tenant(
    session: PortalSession,
    State(service): State<PortalTenantsService>,
    ValidatedJson(input): ValidatedJson<SwitchTenantRequest>,
) -> Result<StatusCode, AppError> {
    service.switch(&session, input.tenant_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The profile of the active Lembaga and the own roles. Any member.
#[utoipa::path(
    get, path = "/tenant", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse.")),
    responses(
        (status = 200, body = TenantDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 409, body = ErrorBody, description = "`no_active_tenant` or `tenant_changed`"),
    ),
)]
pub(super) async fn portal_get_tenant(
    member: Member,
    State(service): State<PortalTenantsService>,
) -> Result<Json<TenantDto>, AppError> {
    Ok(Json(service.profile(&member).await?))
}

/// Edit the profile of the active Lembaga.
#[utoipa::path(
    patch, path = "/tenant", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("tenants:write"))),
    params(("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse.")),
    request_body = UpdateTenantRequest,
    responses(
        (status = 200, body = TenantDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 409, body = ErrorBody, description = "`stale_version`, `no_active_tenant`, or `tenant_changed`"),
        (status = 422, body = ErrorBody),
    ),
)]
pub(super) async fn portal_update_tenant(
    member: Member,
    State(service): State<PortalTenantsService>,
    ValidatedJson(input): ValidatedJson<UpdateTenantRequest>,
) -> Result<Json<TenantDto>, AppError> {
    member.actor.require(Permission::TenantsWrite)?;
    Ok(Json(service.update(&member, input).await?))
}

/// Regencies and cities for a choice. Public data, so any signed-in person.
// S01 exception, authenticated-only: reads a list in code, no private data (ADR 0017).
#[utoipa::path(
    get, path = "/regions/options", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(RegionQuery),
    responses(
        (status = 200, body = RegionOptionList),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
)]
pub(super) async fn portal_region_options(
    _session: PortalSession,
    ValidatedQuery(query): ValidatedQuery<RegionQuery>,
) -> Result<Json<RegionOptionList>, AppError> {
    let limit = usize::try_from(MAX_OPTIONS).unwrap_or_default();
    let items = regions::search(query.q, limit)
        .into_iter()
        .map(|(region, province)| RegionOptionDto {
            id: region.code.to_owned(),
            label: region.name.to_owned(),
            hint: province.to_owned(),
        })
        .collect();
    Ok(Json(RegionOptionList { items }))
}
