//! Bodies of the member routes (H02, H04).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use super::{super::roles::PortalRole, error, validate_reason};

/// One member of the active Lembaga.
#[derive(Debug, Serialize, ToSchema)]
pub(in crate::modules::portal::tenants) struct TenantMemberDto {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub roles: Vec<PortalRole>,
    #[serde(with = "time::serde::rfc3339")]
    pub joined_at: OffsetDateTime,
    pub version: i32,
}

#[derive(Debug, Deserialize, Validate, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(in crate::modules::portal::tenants) struct TenantMemberListQuery {
    /// `name` (default) or `joined_at`; `-` reverses.
    #[validate(length(max = 16))]
    pub sort: Option<String>,
    /// Only members that hold this role.
    pub role: Option<PortalRole>,
    #[validate(length(max = 512))]
    pub cursor: Option<String>,
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<u16>,
}

pub(super) fn validate_roles(roles: &[PortalRole]) -> Result<(), ValidationError> {
    let distinct: HashSet<_> = roles.iter().map(|role| role.code()).collect();
    if roles.is_empty() || distinct.len() != roles.len() {
        Err(error(
            "roles",
            "Pilih minimal satu peran, tanpa pengulangan.",
        ))
    } else {
        Ok(())
    }
}

/// The new set of roles of a member.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub(in crate::modules::portal::tenants) struct TenantMemberRolesRequest {
    #[validate(custom(function = "validate_roles"))]
    pub roles: Vec<PortalRole>,
    /// 5 to 500 characters (BR25). Stored in the audit row.
    #[validate(custom(function = "validate_reason"))]
    pub reason: String,
    /// The `version` that the person read (BR24).
    pub version: i32,
}

/// Body of an action that needs a reason (BR25, S14).
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub(in crate::modules::portal::tenants) struct TenantReasonRequest {
    /// 5 to 500 characters. Stored in the audit row.
    #[validate(custom(function = "validate_reason"))]
    pub reason: String,
}
