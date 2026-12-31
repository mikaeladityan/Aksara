//! The public Google routes (S01). The BFF sends its secret and the client IP.

use axum::{Json, extract::State, http::HeaderMap};
use secrecy::SecretString;

use super::{ClientIp, TAG, user_agent};
use crate::modules::portal::auth::{
    dto::{
        PortalGoogleFinishRequest, PortalGoogleFinishResponse, PortalGoogleLinkRequest,
        PortalGoogleStartResponse, PortalLoginResponse,
    },
    service::{Client, FinishGoogleInput, GoogleOutcome, LinkGoogleInput, PortalAuthService},
};
use platform::{
    ValidatedJson,
    error::{AppError, ErrorBody},
};

/// Start a Google sign-in.
#[utoipa::path(
    post, path = "/auth/google/start", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    responses(
        (status = 200, body = PortalGoogleStartResponse),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "`google_unavailable`, or the rate limit store is down"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_start_google(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
) -> Result<Json<PortalGoogleStartResponse>, AppError> {
    let start = service.start_google(ip).await?;
    Ok(Json(PortalGoogleStartResponse {
        authorization_url: start.authorization_url,
        flow_token: start.flow_token,
    }))
}

/// Finish a Google sign-in: a session, or a link challenge.
#[utoipa::path(
    post, path = "/auth/google/finish", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalGoogleFinishRequest,
    responses(
        (status = 200, body = PortalGoogleFinishResponse),
        (status = 400, body = ErrorBody, description = "Not JSON, or an unknown field"),
        (status = 401, body = ErrorBody, description = "`google_flow_invalid`"),
        (status = 409, body = ErrorBody, description = "`google_other_identity`, or `google_confirm_email`: register by mail link first"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody, description = "`google_email_unverified`, or a bad field"),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "`google_unavailable`, or the rate limit store is down"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_finish_google(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    headers: HeaderMap,
    ValidatedJson(input): ValidatedJson<PortalGoogleFinishRequest>,
) -> Result<Json<PortalGoogleFinishResponse>, AppError> {
    let outcome = service
        .finish_google(FinishGoogleInput {
            code: SecretString::from(input.code),
            state: input.state,
            flow_token: input.flow_token,
            client: Client {
                ip,
                user_agent: user_agent(&headers),
            },
        })
        .await?;
    Ok(Json(match outcome {
        GoogleOutcome::SignedIn(session) => PortalGoogleFinishResponse::Authenticated {
            token: session.token,
            expires_at: session.expires_at,
        },
        GoogleOutcome::LinkRequired {
            challenge_token,
            email,
        } => PortalGoogleFinishResponse::LinkRequired {
            challenge_token,
            email,
        },
    }))
}

/// Link Google to the account with its password and start a session.
#[utoipa::path(
    post, path = "/auth/google/link", tag = TAG,
    extensions(("x-permission" = json!("public"))),
    params(
        ("x-bff-secret" = String, Header, description = "Service secret of the Portal BFF. Without it the API ignores `x-client-ip`."),
        ("x-client-ip" = String, Header, description = "Client IP computed by the BFF, used for the limit per address."),
    ),
    request_body = PortalGoogleLinkRequest,
    responses(
        (status = 200, body = PortalLoginResponse),
        (status = 400, body = ErrorBody, description = "Not JSON, or an unknown field"),
        (status = 401, body = ErrorBody, description = "`invalid_credentials` or `challenge_expired`"),
        (status = 409, body = ErrorBody, description = "`google_other_identity`"),
        (status = 413, body = ErrorBody, description = "Body larger than 8 KiB"),
        (status = 422, body = ErrorBody),
        (status = 429, body = ErrorBody, headers(("retry-after" = String, description = "Seconds to wait")), description = "Limit per address"),
        (status = 503, body = ErrorBody, description = "Rate limit store unavailable; the link fails closed"),
    ),
)]
pub(in crate::modules::portal::auth) async fn portal_link_google(
    State(service): State<PortalAuthService>,
    ClientIp { ip, .. }: ClientIp,
    headers: HeaderMap,
    ValidatedJson(input): ValidatedJson<PortalGoogleLinkRequest>,
) -> Result<Json<PortalLoginResponse>, AppError> {
    let session = service
        .link_google(LinkGoogleInput {
            challenge_token: input.challenge_token,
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
