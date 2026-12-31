//! Thin handlers (A04). `/portal/me*` and logout use the S01 exception, authenticated-only: each
//! touches only the rows of the caller (S05). Sign-in is public.

pub(super) mod google;
pub(super) mod links;

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::USER_AGENT},
};
use secrecy::SecretString;
use uuid::Uuid;

use super::{
    authenticate::PortalSession,
    dto::{
        PortalChangePasswordRequest, PortalLoginRequest, PortalLoginResponse, PortalMeDto,
        PortalSessionList,
    },
    service::{ChangePasswordInput, Client, LoginInput, PortalAuthService},
};
use crate::config::PortalBff;
use platform::{
    ValidatedJson, ValidatedPath,
    error::{AppError, ErrorBody},
};

pub(super) const TAG: &str = "portal-auth";

/// The client IP of the Portal BFF (BR22).
type ClientIp = platform::client_ip::ClientIp<PortalBff>;

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// Start a session with an email and a password. Public (S01). The BFF sends its secret and the
/// client IP.
#[utoipa::path(
    post, path = "/auth/login", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalLoginRequest,
    responses(
        (status = 200, body = PortalLoginResponse),
        (status = 401, body = ErrorBody, description = "`invalid_credentials`: unknown email, wrong password, locked, or no password"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the sign-in fails closed"),
    ),
)]
pub(super) async fn portal_login(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    headers: HeaderMap,
    ValidatedJson(input): ValidatedJson<PortalLoginRequest>,
) -> Result<Json<PortalLoginResponse>, AppError> {
    let session = service
        .login(LoginInput {
            email: input.email,
            password: SecretString::from(input.password),
            client: Client {
                ip,
                user_agent: user_agent(&headers),
            },
        })
        .await?;
    Ok(Json(PortalLoginResponse {
        token: session.token,
        expires_at: session.expires_at,
    }))
}

/// End the current session.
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
pub(super) async fn portal_logout(
    session: PortalSession,
    State(service): State<PortalAuthService>,
) -> Result<StatusCode, AppError> {
    service.logout(&session.actor, session.session_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The signed-in account.
// S01 exception, authenticated-only: reads only the row of the caller.
#[utoipa::path(
    get, path = "/me", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    responses(
        (status = 200, body = PortalMeDto),
        (status = 401, body = ErrorBody),
    ),
)]
pub(super) async fn portal_me(session: PortalSession) -> Json<PortalMeDto> {
    Json(PortalMeDto::from(&session.context))
}

/// Change the own password. Ends every other session.
// S01 exception, authenticated-only: writes only the rows of the caller.
#[utoipa::path(
    post, path = "/me/password", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF. Every attempt counts in the sign-in limit."),
    ),
    request_body = PortalChangePasswordRequest,
    responses(
        (status = 204),
        (status = 401, body = ErrorBody),
        (status = 409, body = ErrorBody, description = "`no_password`"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody, description = "`wrong_password`, `same_password`, or `password_too_common` on its field"),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "The limit per address, or the account is locked"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the change fails closed"),
    ),
)]
pub(super) async fn portal_change_password(
    session: PortalSession,
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    ValidatedJson(input): ValidatedJson<PortalChangePasswordRequest>,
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

/// Active sessions of the signed-in account, at most 10.
// S01 exception, authenticated-only: lists only sessions of the caller.
#[utoipa::path(
    get, path = "/me/sessions", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    responses(
        (status = 200, body = PortalSessionList),
        (status = 401, body = ErrorBody),
    ),
)]
pub(super) async fn portal_list_sessions(
    session: PortalSession,
    State(service): State<PortalAuthService>,
) -> Result<Json<PortalSessionList>, AppError> {
    let items = service
        .list_sessions(&session.actor, session.session_id)
        .await?;
    Ok(Json(PortalSessionList {
        items: items.into_iter().map(Into::into).collect(),
    }))
}

/// End one own session. A session of another account is 404 (S05).
// S01 exception, authenticated-only: scoped to the sessions of the caller.
#[utoipa::path(
    delete, path = "/me/sessions/{id}", tag = TAG,
    security(("bearer" = [])),
    extensions(("x-permission" = json!("authenticated"))),
    params(("id" = Uuid, Path, description = "Session id")),
    responses(
        (status = 204),
        (status = 400, body = ErrorBody),
        (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody),
    ),
)]
pub(super) async fn portal_revoke_session(
    session: PortalSession,
    State(service): State<PortalAuthService>,
    ValidatedPath(id): ValidatedPath<Uuid>,
) -> Result<StatusCode, AppError> {
    service.revoke_session(&session.actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
