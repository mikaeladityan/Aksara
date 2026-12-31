//! Bodies of the registration and reset routes. A body with a token, a password, or personal data
//! prints `Name { *** }` (S03).

use platform::{redact::redacted_debug, trim::trimmed};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

use super::super::model::OpenRegistration;

redacted_debug!(
    PortalRegistrationRequest,
    PortalLinkRequest,
    PortalRegistrationConfirmRequest,
    PortalPasswordResetRequest,
    PortalPasswordResetConfirmRequest,
    PortalRegistrationDraft
);

/// Body of `POST /portal/auth/registrations`.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalRegistrationRequest {
    #[serde(deserialize_with = "trimmed")]
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    #[serde(deserialize_with = "trimmed")]
    #[validate(email, length(min = 3, max = 254))]
    pub email: String,
}

/// The token of a mail link. It travels in a body, never in a path or a query.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalLinkRequest {
    #[validate(length(min = 1, max = 1024))]
    pub token: String,
}

/// Body of `POST /portal/auth/registrations/confirm`.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalRegistrationConfirmRequest {
    #[validate(length(min = 1, max = 1024))]
    pub token: String,
    /// The person can correct the name here (BR26).
    #[serde(deserialize_with = "trimmed")]
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    /// 12 to 128 characters, no composition rule (BR6).
    #[validate(length(min = 12, max = 128))]
    pub password: String,
}

/// Body of `POST /portal/auth/password-resets`.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalPasswordResetRequest {
    #[serde(deserialize_with = "trimmed")]
    #[validate(email, length(min = 3, max = 254))]
    pub email: String,
}

/// Body of `POST /portal/auth/password-resets/confirm`.
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PortalPasswordResetConfirmRequest {
    #[validate(length(min = 1, max = 1024))]
    pub token: String,
    /// 12 to 128 characters, no composition rule (BR6).
    #[validate(length(min = 12, max = 128))]
    pub password: String,
}

/// What the confirmation page shows.
#[derive(Serialize, ToSchema)]
pub struct PortalRegistrationDraft {
    pub name: String,
    pub email: String,
}

impl From<OpenRegistration> for PortalRegistrationDraft {
    fn from(open: OpenRegistration) -> Self {
        Self {
            name: open.name,
            email: open.email,
        }
    }
}
