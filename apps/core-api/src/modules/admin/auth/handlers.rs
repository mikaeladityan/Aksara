//! Thin handlers (A04). `/admin/me/*` and logout use the S01 exception, authenticated-only: each
//! touches only the rows of the caller. Login is public.

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::USER_AGENT},
};
use secrecy::{ExposeSecret, SecretString};
use uuid::Uuid;

use super::{
    authenticate::AdminSession,
    dto::{
        AdminMeDto, AdminSessionList, ChangePasswordRequest, LoginRequest, LoginResponse,
        MfaCodeRequest, MfaEnrollmentResponse, MfaLoginResponse, RecoveryCodesResponse,
        VerifyMfaRequest,
    },
    service::{AdminAuthService, ChangePasswordInput, LoginInput, LoginOutcome, VerifyMfaInput},
};
use crate::config::AdminBff;
use platform::{
    self, ValidatedJson, ValidatedPath,
    error::{AppError, ErrorBody},
};

pub(super) const TAG: &str = "admin-auth";

/// The client IP of the admin BFF (BR13).
type ClientIp = platform::client_ip::ClientIp<AdminBff>;

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// Check the password. An `Account` with MFA gets a challenge, not a session. Public: no `AdminSession`
/// extractor (S01). The BFF sends its secret and the client IP.
#[utoipa::path(
    post, path = "/auth/login", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the admin BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the per-IP login limit."),
    ),
    request_body = LoginRequest,
    responses(
        (status = 200, body = LoginResponse),
        (status = 401, body = ErrorBody, description = "`invalid_credentials`: unknown email, wrong password, locked, or suspended"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Per-IP limit"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; login fails closed"),
    ),
)]
pub(super) async fn login(
    State(service): State<AdminAuthService>,
    ClientIp { ip, .. }: ClientIp,
    headers: HeaderMap,
    ValidatedJson(input): ValidatedJson<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let out = service
        .login(LoginInput {
            email: input.email,
            password: SecretString::from(input.password),
            ip,
            user_agent: user_agent(&headers),
        })
        .await?;
    Ok(Json(match out {
        LoginOutcome::SignedIn(session) => LoginResponse::Authenticated {
            token: session.token,
            expires_at: session.expires_at,
        },
        LoginOutcome::MfaRequired(challenge) => LoginResponse::MfaRequired {
            challenge_token: challenge.token,
            expires_at: challenge.expires_at,
        },
    }))
}

/// Finish a sign-in with a code. Public: the challenge token proves the password step (S01).
#[utoipa::path(
    post, path = "/auth/mfa", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the admin BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the per-IP limit."),
    ),
    request_body = VerifyMfaRequest,
    responses(
        (status = 200, body = MfaLoginResponse),
        (status = 401, body = ErrorBody, description = "`invalid_code`: wrong or used code. `challenge_expired`: start the sign-in again"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "The per-IP limit, or the account is locked after repeated failures"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the sign-in fails closed"),
    ),
)]
pub(super) async fn verify_mfa(
    State(service): State<AdminAuthService>,
    ClientIp { ip, .. }: ClientIp,
    headers: HeaderMap,
    ValidatedJson(input): ValidatedJson<VerifyMfaRequest>,
) -> Result<Json<MfaLoginResponse>, AppError> {
    let session = service
        .verify_mfa(VerifyMfaInput {
            challenge_token: input.challenge_token,
            code: SecretString::from(input.code),
            ip,
            user_agent: user_agent(&headers),
        })
        .await?;
    Ok(Json(MfaLoginResponse {
        token: session.token,
        expires_at: session.expires_at,
    }))
}

/// Make a TOTP secret for the signed-in `Account`. A second call replaces an unconfirmed secret.
// S01 exception, authenticated-only: writes only the row of the caller.
#[utoipa::path(
    post, path = "/me/mfa/enrollment", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    responses(
        (status = 200, body = MfaEnrollmentResponse),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "`password_change_required`"),
        (status = 409, body = ErrorBody, description = "`mfa_already_enrolled`"),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "The account is locked after repeated failures"),
    ),
)]
pub(super) async fn enroll_mfa(
    session: AdminSession,
    State(service): State<AdminAuthService>,
) -> Result<Json<MfaEnrollmentResponse>, AppError> {
    let enrollment = service
        .enroll_mfa(&session.actor, &session.context.email)
        .await?;
    Ok(Json(MfaEnrollmentResponse {
        secret: enrollment.secret.expose_secret().to_owned(),
        otpauth_uri: enrollment.otpauth_uri.expose_secret().to_owned(),
    }))
}

/// Turn MFA on with the first code. Returns the recovery codes once and ends every other session.
// S01 exception, authenticated-only: writes only the rows of the caller.
#[utoipa::path(
    post, path = "/me/mfa/confirm", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the admin BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the per-IP limit."),
    ),
    request_body = MfaCodeRequest,
    responses(
        (status = 200, body = RecoveryCodesResponse),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "`password_change_required`"),
        (status = 409, body = ErrorBody, description = "`mfa_not_started` or `mfa_already_enrolled`"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody, description = "A wrong code is on `code`"),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "The per-IP limit, or the account is locked after repeated failures"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the request fails closed"),
    ),
)]
pub(super) async fn confirm_mfa(
    session: AdminSession,
    State(service): State<AdminAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<MfaCodeRequest>,
) -> Result<Json<RecoveryCodesResponse>, AppError> {
    let recovery_codes = service
        .confirm_mfa(
            &session.actor,
            session.session_id,
            &SecretString::from(input.code),
            ip,
        )
        .await?;
    Ok(Json(RecoveryCodesResponse { recovery_codes }))
}

/// Replace the recovery codes of the signed-in `Account`. The old ones stop working.
// S01 exception, authenticated-only: writes only the rows of the caller.
#[utoipa::path(
    post, path = "/me/mfa/recovery-codes", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the admin BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the per-IP limit."),
    ),
    request_body = MfaCodeRequest,
    responses(
        (status = 200, body = RecoveryCodesResponse),
        (status = 401, body = ErrorBody),
        (status = 403, body = ErrorBody, description = "`password_change_required` or `mfa_enrollment_required`"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody, description = "A wrong code is on `code`"),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "The per-IP limit, or the account is locked after repeated failures"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the request fails closed"),
    ),
)]
pub(super) async fn renew_recovery_codes(
    session: AdminSession,
    State(service): State<AdminAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<MfaCodeRequest>,
) -> Result<Json<RecoveryCodesResponse>, AppError> {
    let recovery_codes = service
        .renew_recovery_codes(&session.actor, &SecretString::from(input.code), ip)
        .await?;
    Ok(Json(RecoveryCodesResponse { recovery_codes }))
}

/// Revoke the current session.
// S01 exception, authenticated-only: touches only the session of the caller.
#[utoipa::path(
    post, path = "/auth/logout", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    responses(
        (status = 204),
        (status = 401, body = ErrorBody),
    ),
)]
pub(super) async fn logout(
    session: AdminSession,
    State(service): State<AdminAuthService>,
) -> Result<StatusCode, AppError> {
    service.logout(&session.actor, session.session_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The signed-in Internal Admin: name, email, Division, Position, and permission keys.
// S01 exception, authenticated-only: reads only the row of the caller.
#[utoipa::path(
    get, path = "/me", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    responses(
        (status = 200, body = AdminMeDto),
        (status = 401, body = ErrorBody),
    ),
)]
pub(super) async fn me(session: AdminSession) -> Json<AdminMeDto> {
    Json(AdminMeDto::from(&session.context))
}

/// Change the password of the signed-in `Account`. Revokes every other session.
// S01 exception, authenticated-only: writes only the row of the caller.
#[utoipa::path(
    post, path = "/me/password", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the admin BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF. Every attempt counts in the per-IP login bucket."),
    ),
    request_body = ChangePasswordRequest,
    responses(
        (status = 204),
        (status = 401, body = ErrorBody),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody, description = "Field errors; a wrong current password is on `current_password`"),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "The per-IP limit, or the account is locked after repeated failures"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the change fails closed"),
    ),
)]
pub(super) async fn change_password(
    session: AdminSession,
    State(service): State<AdminAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<ChangePasswordRequest>,
) -> Result<StatusCode, AppError> {
    service
        .change_password(
            &session.actor,
            session.session_id,
            ChangePasswordInput {
                current_password: SecretString::from(input.current_password),
                new_password: SecretString::from(input.new_password),
                email: session.context.email.clone(),
                name: session.context.name.clone(),
                ip,
            },
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Active sessions of the signed-in `Account`, at most 10.
// S01 exception, authenticated-only: lists only sessions of the caller.
#[utoipa::path(
    get, path = "/me/sessions", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    responses(
        (status = 200, body = AdminSessionList),
        (status = 401, body = ErrorBody),
    ),
)]
pub(super) async fn list_sessions(
    session: AdminSession,
    State(service): State<AdminAuthService>,
) -> Result<Json<AdminSessionList>, AppError> {
    let items = service
        .list_sessions(&session.actor, session.session_id)
        .await?;
    Ok(Json(AdminSessionList {
        items: items.into_iter().map(Into::into).collect(),
    }))
}

/// Revoke one session of the signed-in `Account`. A session of another `Account` is 404 (S05).
// S01 exception, authenticated-only: scoped to the sessions of the caller.
#[utoipa::path(
    delete, path = "/me/sessions/{id}", tag = TAG,
    extensions(("x-permission" = json!("authenticated"))),
    params(("id" = Uuid, Path, description = "Session id")),
    security(("bearer" = [])),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
    ),
)]
pub(super) async fn revoke_session(
    session: AdminSession,
    State(service): State<AdminAuthService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    service.revoke_session(&session.actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
