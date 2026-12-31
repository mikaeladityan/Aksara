//! Bodies of the invitation routes (H02, H04).

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

use super::{
    super::{dto::TenantKind, roles::PortalRole},
    members::validate_roles,
};

/// One open invitation of the active Lembaga.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub(in crate::modules::portal::tenants) struct TenantInvitationDto {
    pub id: Uuid,
    pub email: String,
    pub roles: Vec<PortalRole>,
    pub inviter_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}

#[derive(Debug, Deserialize, Validate, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(in crate::modules::portal::tenants) struct TenantInvitationListQuery {
    /// `expires_at` (default); `-` reverses.
    #[validate(length(max = 16))]
    pub sort: Option<String>,
    #[validate(length(max = 512))]
    pub cursor: Option<String>,
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<u16>,
}

/// Invite one email. The service lowers the case.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub(in crate::modules::portal::tenants) struct InvitationRequest {
    #[validate(length(max = 254), custom(function = "validate_address"))]
    pub email: String,
    #[validate(custom(function = "validate_roles"))]
    pub roles: Vec<PortalRole>,
}

/// The `email` rule of `validator`, after the spaces around.
fn validate_address(email: &str) -> Result<(), validator::ValidationError> {
    if validator::ValidateEmail::validate_email(&email.trim()) {
        Ok(())
    } else {
        Err(super::error("email", "Masukkan alamat email yang benar."))
    }
}

/// An open invitation of the caller, in the list.
#[derive(Debug, Serialize, ToSchema)]
pub(in crate::modules::portal::tenants) struct MyInvitationDto {
    pub id: Uuid,
    pub tenant_name: String,
    pub roles: Vec<PortalRole>,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}

/// At most 100, the one that ends first at the top.
#[derive(Debug, Serialize, ToSchema)]
pub(in crate::modules::portal::tenants) struct MyInvitationList {
    pub items: Vec<MyInvitationDto>,
}

/// What an invited person reads before the answer (BR13).
#[derive(Debug, Serialize, ToSchema)]
pub(in crate::modules::portal::tenants) struct MyInvitationDetailDto {
    pub id: Uuid,
    pub tenant_name: String,
    pub kind: TenantKind,
    pub city: String,
    pub inviter_name: String,
    pub roles: Vec<PortalRole>,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}
