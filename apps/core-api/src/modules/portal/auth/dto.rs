//! Request and response bodies of `/portal/auth/*` and `/portal/me*`. Each name starts with
//! `Portal`: the OpenAPI document keys schemas by name.

mod google;
mod links;

pub use google::{
    PortalGoogleFinishRequest, PortalGoogleFinishResponse, PortalGoogleLinkRequest,
    PortalGoogleStartResponse,
};
pub use links::{
    PortalLinkRequest, PortalPasswordResetConfirmRequest, PortalPasswordResetRequest,
    PortalRegistrationConfirmRequest, PortalRegistrationDraft, PortalRegistrationRequest,
};

use platform::redact::redacted_debug;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use super::{
    model::{SessionContext, SessionRow},
    service::SessionListItem,
};

// The bodies that carry a password or a token print `Name { *** }` (S03).
redacted_debug!(
    PortalLoginRequest,
    PortalLoginResponse,
    PortalChangePasswordRequest
);

/// Body of `POST /portal/auth/login`. The policy for a new password does not apply here: the
/// length range only bounds the hash cost.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalLoginRequest {
    #[validate(length(min = 3, max = 254))]
    pub email: String,
    #[validate(length(min = 1, max = 128))]
    pub password: String,
}

/// A new session. Only the BFF reads it; the browser never sees a token (FA02).
#[derive(Serialize, ToSchema)]
pub struct PortalLoginResponse {
    /// PASETO `v4.local` access token that carries only the session id.
    pub token: String,
    /// Absolute end of the session. The BFF uses it as the cookie lifetime.
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}

/// The signed-in Portal account.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalMeDto {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    /// False for an account that came from Google and never set a password.
    pub has_password: bool,
    pub google_linked: bool,
}

/// Body of `POST /portal/me/password`.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalChangePasswordRequest {
    #[validate(length(min = 1, max = 128))]
    pub current_password: String,
    /// 12 to 128 characters, no composition rule (BR6).
    #[validate(length(min = 12, max = 128))]
    pub new_password: String,
}

/// One active session of the signed-in account.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalSessionDto {
    pub id: Uuid,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub last_seen_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
    /// True for the session that made this request.
    pub current: bool,
}

/// At most 10 sessions (BR10), so the list has no cursor.
#[derive(Debug, Serialize, ToSchema)]
pub struct PortalSessionList {
    pub items: Vec<PortalSessionDto>,
}

impl From<&SessionContext> for PortalMeDto {
    fn from(context: &SessionContext) -> Self {
        Self {
            id: context.account_id,
            name: context.name.clone(),
            email: context.email.clone(),
            has_password: context.has_password,
            google_linked: context.google_linked,
        }
    }
}

impl From<SessionListItem> for PortalSessionDto {
    fn from(item: SessionListItem) -> Self {
        let SessionRow {
            id,
            ip,
            user_agent,
            created_at,
            last_seen_at,
            expires_at,
        } = item.row;
        Self {
            id,
            ip,
            user_agent,
            created_at,
            last_seen_at,
            expires_at,
            current: item.current,
        }
    }
}
