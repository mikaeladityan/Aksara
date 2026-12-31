//! The public routes of the mail links (S01). The BFF sends its secret and the client IP.
//! The order is fixed: body, limit of the address, mail slot, work (plan N1).

use axum::{Json, extract::State, http::StatusCode};
use secrecy::SecretString;

use super::{ClientIp, TAG};
use crate::modules::portal::auth::{
    dto::{
        PortalLinkRequest, PortalPasswordResetConfirmRequest, PortalPasswordResetRequest,
        PortalRegistrationConfirmRequest, PortalRegistrationDraft, PortalRegistrationRequest,
    },
    service::{
        ConfirmRegistrationInput, PortalAuthService, ResetPasswordInput, StartRegistrationInput,
    },
};
use platform::{
    ValidatedJson,
    error::{AppError, ErrorBody},
};

/// Start a registration. The answer says nothing about the account (BR5).
#[utoipa::path(
    post, path = "/auth/registrations", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalRegistrationRequest,
    responses(
        (status = 202),
        (status = 400, body = ErrorBody, description = "Not JSON, or an unknown field"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the request fails closed"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_start_registration(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<PortalRegistrationRequest>,
) -> Result<StatusCode, AppError> {
    service
        .start_registration(StartRegistrationInput {
            name: input.name,
            email: input.email,
            ip,
        })
        .await?;
    Ok(StatusCode::ACCEPTED)
}

/// Read the name and email behind a confirmation link. Changes nothing.
#[utoipa::path(
    post, path = "/auth/registrations/open", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalLinkRequest,
    responses(
        (status = 200, body = PortalRegistrationDraft),
        (status = 404, body = ErrorBody, description = "`link_invalid`: ended, used, replaced, or forged"),
        (status = 400, body = ErrorBody, description = "Not JSON, or an unknown field"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the request fails closed"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_open_registration(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<PortalLinkRequest>,
) -> Result<Json<PortalRegistrationDraft>, AppError> {
    let open = service.open_registration(&input.token, ip).await?;
    Ok(Json(open.into()))
}

/// Create the account with its first password.
#[utoipa::path(
    post, path = "/auth/registrations/confirm", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalRegistrationConfirmRequest,
    responses(
        (status = 204),
        (status = 404, body = ErrorBody, description = "`link_invalid`: ended, used, replaced, or forged"),
        (status = 400, body = ErrorBody, description = "Not JSON, or an unknown field"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the request fails closed"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_confirm_registration(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<PortalRegistrationConfirmRequest>,
) -> Result<StatusCode, AppError> {
    service
        .confirm_registration(ConfirmRegistrationInput {
            token: input.token,
            name: input.name,
            password: SecretString::from(input.password),
            ip,
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Ask for a reset link. The answer is the same for every email (BR11).
#[utoipa::path(
    post, path = "/auth/password-resets", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalPasswordResetRequest,
    responses(
        (status = 202),
        (status = 400, body = ErrorBody, description = "Not JSON, or an unknown field"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the request fails closed"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_start_password_reset(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<PortalPasswordResetRequest>,
) -> Result<StatusCode, AppError> {
    service.start_password_reset(&input.email, ip).await?;
    Ok(StatusCode::ACCEPTED)
}

/// Check a reset link. Changes nothing.
#[utoipa::path(
    post, path = "/auth/password-resets/open", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalLinkRequest,
    responses(
        (status = 204),
        (status = 404, body = ErrorBody, description = "`link_invalid`: ended, used, replaced, or forged"),
        (status = 400, body = ErrorBody, description = "Not JSON, or an unknown field"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the request fails closed"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_open_password_reset(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<PortalLinkRequest>,
) -> Result<StatusCode, AppError> {
    service.open_password_reset(&input.token, ip).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Save the new password and end every session (BR14).
#[utoipa::path(
    post, path = "/auth/password-resets/confirm", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalPasswordResetConfirmRequest,
    responses(
        (status = 204),
        (status = 404, body = ErrorBody, description = "`link_invalid`: ended, used, replaced, or forged"),
        (status = 400, body = ErrorBody, description = "Not JSON, or an unknown field"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the request fails closed"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_reset_password(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<PortalPasswordResetConfirmRequest>,
) -> Result<StatusCode, AppError> {
    service
        .reset_password(ResetPasswordInput {
            token: input.token,
            password: SecretString::from(input.password),
            ip,
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
