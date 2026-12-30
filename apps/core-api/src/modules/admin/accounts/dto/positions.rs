//! DTOs of the Positions.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use super::version_or_invalid;
use crate::modules::admin::accounts::model::PositionRow;

/// One Position with the number of Roles that use it.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminPositionDto {
    pub id: Uuid,
    pub name: String,
    /// 1 is the highest; absent for a system Position.
    pub rank: Option<i32>,
    /// "Lintas divisi".
    pub is_cross_division: bool,
    /// A system Position never changes.
    pub is_system: bool,
    /// Starts at 1 and adds 1 on every change of the row, a new rank included (OR9).
    pub version: i32,
    pub role_count: i64,
}

/// Every Position by rank, the system one last. At most 100, so the list has no cursor.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminPositionList {
    pub items: Vec<AdminPositionDto>,
}

/// Body of `POST /admin/positions`. The new Position gets the last rank.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminCreatePositionRequest {
    /// 1 to 100 characters after the trim.
    #[validate(length(min = 1, max = 400))]
    pub name: String,
    #[serde(default)]
    pub is_cross_division: bool,
}

/// Body of `PATCH /admin/positions/{id}`. At least one field besides `version`.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminUpdatePositionRequest {
    /// The `version` the caller read. A value that is not the stored one is 409 `stale_version`.
    #[serde(default, deserialize_with = "version_or_invalid")]
    #[schema(required = true, minimum = 1)]
    #[validate(range(min = 1))]
    pub version: i32,
    /// 1 to 100 characters after the trim.
    #[validate(length(min = 1, max = 400))]
    pub name: Option<String>,
    pub is_cross_division: Option<bool>,
}

/// One Position of a new order, at the `version` that the caller read.
#[derive(Debug, Serialize, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminPositionVersion {
    pub id: Uuid,
    #[serde(default, deserialize_with = "version_or_invalid")]
    #[schema(required = true, minimum = 1)]
    #[validate(range(min = 1))]
    pub version: i32,
}

/// Body of `PUT /admin/positions/order` (OR7).
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminPositionOrderRequest {
    /// Every normal Position once, highest first. Another set, or a `version` that is not the
    /// stored one, is 409 `order_stale`.
    #[validate(length(max = 100), nested)]
    pub positions: Vec<AdminPositionVersion>,
}

impl From<PositionRow> for AdminPositionDto {
    fn from(row: PositionRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            rank: row.rank,
            is_cross_division: row.is_cross_division,
            is_system: row.is_system,
            version: row.version,
            role_count: row.role_count,
        }
    }
}

impl From<Vec<PositionRow>> for AdminPositionList {
    fn from(rows: Vec<PositionRow>) -> Self {
        Self {
            items: rows.into_iter().map(AdminPositionDto::from).collect(),
        }
    }
}
