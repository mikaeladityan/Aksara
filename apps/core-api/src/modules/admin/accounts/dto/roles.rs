//! DTOs of the Roles and their key sets.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use super::version_or_invalid;
use crate::{modules::admin::accounts::service::RoleDetail, permission::Permission};

/// A Division is active, or hidden (`inactive`).
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdminDivisionState {
    Active,
    Inactive,
}

/// The Division of a Role.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminRoleDivision {
    pub id: Uuid,
    pub name: String,
    pub status: AdminDivisionState,
}

/// The Position of a Role.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminRolePosition {
    pub id: Uuid,
    pub name: String,
    /// 1 is the highest; absent for a system Position.
    pub rank: Option<i32>,
    pub is_cross_division: bool,
    /// A Role of a system Position holds every key and never changes.
    pub is_system: bool,
}

/// One Role with its keys.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminRoleDetailDto {
    pub id: Uuid,
    pub division: AdminRoleDivision,
    pub position: AdminRolePosition,
    /// Keys stored for the Role. A system Role stores none and holds every key.
    pub permissions: Vec<Permission>,
    pub account_count: i64,
    /// Starts at 1 and adds 1 on every change of the key set (OR9).
    pub version: i32,
}

/// Body of `POST /admin/roles` (OR5). The pair never changes after the create.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminCreateRoleRequest {
    pub division_id: Uuid,
    pub position_id: Uuid,
}

/// Body of `PUT /admin/roles/{id}/permissions` (OR6).
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminSetPermissionsRequest {
    /// The `version` the caller read. A value that is not the stored one is 409 `stale_version`.
    #[serde(default, deserialize_with = "version_or_invalid")]
    #[schema(required = true, minimum = 1)]
    #[validate(range(min = 1))]
    pub version: i32,
    /// The full key set. A key outside the registry is 422 `unknown_key`.
    #[validate(length(max = 64))]
    pub permissions: Vec<String>,
    #[validate(length(min = 3, max = 500))]
    pub reason: String,
}

impl From<RoleDetail> for AdminRoleDetailDto {
    fn from(detail: RoleDetail) -> Self {
        let row = detail.row;
        Self {
            id: row.id,
            division: AdminRoleDivision {
                id: row.division_id,
                name: row.division_name,
                status: row.division_active.into(),
            },
            position: AdminRolePosition {
                id: row.position_id,
                name: row.position_name,
                rank: row.position_rank,
                is_cross_division: row.is_cross_division,
                is_system: row.is_system,
            },
            permissions: detail
                .keys
                .iter()
                .filter_map(|key| Permission::admin_from_key(key))
                .collect(),
            account_count: row.account_count,
            version: row.version,
        }
    }
}
