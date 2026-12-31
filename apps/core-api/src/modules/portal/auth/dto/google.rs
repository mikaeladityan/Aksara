//! Bodies of the Google routes. Each holds a token, a code, or personal data and prints
//! `Name { *** }` (S03).

use platform::redact::redacted_debug;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use validator::Validate;

redacted_debug!(
    PortalGoogleStartResponse,
    PortalGoogleFinishRequest,
    PortalGoogleFinishResponse,
    PortalGoogleLinkRequest
);

/// The BFF keeps `flow_token` in a cookie and sends the browser to `authorization_url`.
#[derive(Serialize, ToSchema)]
pub struct PortalGoogleStartResponse {
    pub authorization_url: String,
    pub flow_token: String,
}

/// What Google returned, and the flow that the BFF kept.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalGoogleFinishRequest {
    #[validate(length(min = 1, max = 2048))]
    pub code: String,
    #[validate(length(min = 1, max = 128))]
    pub state: String,
    #[validate(length(min = 1, max = 2048))]
    pub flow_token: String,
}

/// Only the BFF reads it; the browser never sees a session token (FA02).
#[derive(Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PortalGoogleFinishResponse {
    Authenticated {
        /// PASETO `v4.local` access token that carries only the session id.
        token: String,
        /// Absolute end of the session.
        #[serde(with = "time::serde::rfc3339")]
        expires_at: OffsetDateTime,
    },
    /// The email has an account: `POST /portal/auth/google/link` needs this token and the password.
    LinkRequired {
        challenge_token: String,
        email: String,
    },
}

/// Body of `POST /portal/auth/google/link`.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalGoogleLinkRequest {
    #[validate(length(min = 1, max = 2048))]
    pub challenge_token: String,
    #[validate(length(min = 1, max = 128))]
    pub password: String,
}
