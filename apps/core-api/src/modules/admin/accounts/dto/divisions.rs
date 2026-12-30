//! DTOs of the Divisions.

use serde::{Deserialize, Deserializer, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use super::{AdminDivisionState, version_or_invalid};
use crate::modules::admin::accounts::model::DivisionRow;

/// One Division.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminDivisionDto {
    pub id: Uuid,
    /// Absent for a top Division.
    pub parent_id: Option<Uuid>,
    pub name: String,
    /// `inactive` is a hidden Division.
    pub status: AdminDivisionState,
    /// The system Division never changes.
    pub is_system: bool,
    /// Starts at 1 and adds 1 on every change (OR9).
    pub version: i32,
}

/// Body of `POST /admin/divisions`.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminCreateDivisionRequest {
    /// 1 to 100 characters after the trim.
    #[validate(length(min = 1, max = 400))]
    pub name: String,
    /// Absent or null for a top Division.
    pub parent_id: Option<Uuid>,
}

/// Body of `PATCH /admin/divisions/{id}`. At least one of `name` and `parent_id`.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminUpdateDivisionRequest {
    /// The `version` the caller read. A value that is not the stored one is 409 `stale_version`.
    #[serde(default, deserialize_with = "version_or_invalid")]
    #[schema(required = true, minimum = 1)]
    #[validate(range(min = 1))]
    pub version: i32,
    /// 1 to 100 characters after the trim.
    #[validate(length(min = 1, max = 400))]
    pub name: Option<String>,
    /// Absent keeps the parent; null moves the Division to the top.
    #[serde(default, deserialize_with = "sent")]
    #[schema(value_type = Option<Uuid>)]
    pub parent_id: Option<Option<Uuid>>,
}

/// Marks a field that the body holds, so a null differs from an absent field.
fn sent<'de, D>(deserializer: D) -> Result<Option<Option<Uuid>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<Uuid>::deserialize(deserializer).map(Some)
}

impl From<bool> for AdminDivisionState {
    fn from(active: bool) -> Self {
        if active { Self::Active } else { Self::Inactive }
    }
}

impl From<DivisionRow> for AdminDivisionDto {
    fn from(row: DivisionRow) -> Self {
        Self {
            id: row.id,
            parent_id: row.parent_id,
            name: row.name,
            status: row.active.into(),
            is_system: row.is_system,
            version: row.version,
        }
    }
}
