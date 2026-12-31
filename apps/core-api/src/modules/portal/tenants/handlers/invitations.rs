//! Thin handlers of the invitation routes (A04). A tenant route takes its Lembaga from the session
//! (`Member`); an own route touches the invitations of the own email only.

use axum::{
    Json,
    extract::State,
    http::{HeaderValue, StatusCode, header::RETRY_AFTER},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use super::{
    super::{
        dto::{
            InvitationRequest, MyInvitationDetailDto, MyInvitationList, TenantInvitationDto,
            TenantInvitationListQuery,
        },
        error::TenantError,
        service::{Member, PortalTenantsService},
    },
    TAG,
};
use crate::{config::PortalBff, modules::portal::auth::PortalSession, permission::Permission};
use platform::{
    IdempotencyKey, ValidatedJson, ValidatedPath, ValidatedQuery,
    error::{AppError, ErrorBody},
    pagination::CursorPage,
};

/// The client IP of the Portal BFF (S15).
type ClientIp = platform::client_ip::ClientIp<PortalBff>;

/// The refusal with the time to wait, for the two limits of a mail request.
fn refusal(error: TenantError) -> Response {
    let wait = match &error {
        TenantError::InvitationLimit { retry_after_secs } => Some(*retry_after_secs),
        _ => None,
    };
    let mut response = AppError::from(error).into_response();
    if let Some(wait) = wait {
        response
            .headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from(wait));
    }
    response
}

/// The open invitations of the active Lembaga.
#[utoipa::path(
    get, path = "/tenant/invitations", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("members:read"))),
    params(
        TenantInvitationListQuery,
        ("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse."),
    ),
    responses(
        (status = 200, body = CursorPage<TenantInvitationDto>),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 409, body = ErrorBody, description = "`no_active_tenant` or `tenant_changed`"),
        (status = 422, body = ErrorBody),
        (status = 504, body = ErrorBody, description = "`timeout`"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_list_invitations(
    member: Member,
    State(service): State<PortalTenantsService>,
    ValidatedQuery(query): ValidatedQuery<TenantInvitationListQuery>,
) -> Result<Json<CursorPage<TenantInvitationDto>>, AppError> {
    member.actor.require(Permission::MembersRead)?;
    Ok(Json(service.list_invitations(&member, query).await?))
}

/// Invite one email. The BFF sends its secret and the client IP.
#[utoipa::path(
    post, path = "/tenant/invitations", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("members:write"))),
    params(
        ("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse."),
        ("idempotency-key" = Uuid, Header, description = "One key per form instance (S11)."),
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF."),
    ),
    request_body = InvitationRequest,
    responses(
        (status = 201, body = TenantInvitationDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member`"),
        (status = 409, body = ErrorBody, description = "`already_member`, `already_invited`, `idempotency_in_progress`, `no_active_tenant`, or `tenant_changed`"),
        (status = 422, body = ErrorBody, description = "Validation failed, or `idempotency_key_reused`"),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "`invitation_limit`, or the limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_invite(
    member: Member,
    State(service): State<PortalTenantsService>,
    ClientIp { ip, .. }: ClientIp,
    IdempotencyKey(key): IdempotencyKey,
    ValidatedJson(input): ValidatedJson<InvitationRequest>,
) -> Result<Response, AppError> {
    member.actor.require(Permission::MembersWrite)?;
    Ok(match service.invite(&member, key, ip, input).await {
        Ok(invitation) => (StatusCode::CREATED, Json(invitation)).into_response(),
        Err(error) => refusal(error),
    })
}

/// Seven new days and a new mail.
#[utoipa::path(
    post, path = "/tenant/invitations/{id}/resend", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("members:write"))),
    params(
        ("id" = Uuid, Path, description = "Invitation id"),
        ("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse."),
        ("idempotency-key" = Uuid, Header, description = "One key per click (S11)."),
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF."),
    ),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member` or `not_found`"),
        (status = 409, body = ErrorBody, description = "`invitation_ended`, `idempotency_in_progress`, `no_active_tenant`, or `tenant_changed`"),
        (status = 422, body = ErrorBody, description = "`idempotency_key_reused`"),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "`invitation_limit`, or the limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_resend_invitation(
    member: Member,
    State(service): State<PortalTenantsService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedPath(id): ValidatedPath<Uuid>,
    IdempotencyKey(key): IdempotencyKey,
) -> Result<Response, AppError> {
    member.actor.require(Permission::MembersWrite)?;
    Ok(match service.resend(&member, key, ip, id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => refusal(error),
    })
}

/// Take an invitation back.
#[utoipa::path(
    post, path = "/tenant/invitations/{id}/withdraw", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("members:write"))),
    params(
        ("id" = Uuid, Path, description = "Invitation id"),
        ("x-expected-tenant" = Uuid, Header, description = "The Lembaga that the page shows. It can only refuse."),
    ),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody, description = "`not_a_member` or `not_found`"),
        (status = 409, body = ErrorBody, description = "`invitation_ended`, `no_active_tenant`, or `tenant_changed`"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_withdraw_invitation(
    member: Member,
    State(service): State<PortalTenantsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    member.actor.require(Permission::MembersWrite)?;
    service.withdraw(&member, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The open invitations of the own email.
// S01 exception, authenticated-only: reads only the invitations of the own email.
#[utoipa::path(
    get, path = "/me/invitations", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    responses((status = 200, body = MyInvitationList), (status = 401, body = ErrorBody)),
)]
pub(in crate::modules::portal::tenants) async fn portal_my_invitations(
    session: PortalSession,
    State(service): State<PortalTenantsService>,
) -> Result<Json<MyInvitationList>, AppError> {
    Ok(Json(service.own_invitations(&session).await?))
}

/// One open invitation of the own email. Every other one is 404 (BR11).
// S01 exception, authenticated-only: reads only the invitations of the own email.
#[utoipa::path(
    get, path = "/me/invitations/{id}", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(("id" = Uuid, Path, description = "Invitation id")),
    responses(
        (status = 200, body = MyInvitationDetailDto),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_my_invitation(
    session: PortalSession,
    State(service): State<PortalTenantsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<Json<MyInvitationDetailDto>, AppError> {
    Ok(Json(service.own_invitation(&session, id).await?))
}

/// Become a member. The Lembaga becomes active.
// S01 exception, authenticated-only: writes only for the own email and account.
#[utoipa::path(
    post, path = "/me/invitations/{id}/accept", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(("id" = Uuid, Path, description = "Invitation id")),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`invitation_ended` or `owner_limit`"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_accept_invitation(
    session: PortalSession,
    State(service): State<PortalTenantsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    service.accept(&session, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Refuse an invitation.
// S01 exception, authenticated-only: writes only for the own email.
#[utoipa::path(
    post, path = "/me/invitations/{id}/decline", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(("id" = Uuid, Path, description = "Invitation id")),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`invitation_ended`"),
    ),
)]
pub(in crate::modules::portal::tenants) async fn portal_decline_invitation(
    session: PortalSession,
    State(service): State<PortalTenantsService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    service.decline(&session, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
