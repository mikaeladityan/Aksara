//! DTOs of the organization chart.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{AdminDivisionState, AdminRolePosition};
use crate::modules::admin::accounts::{model::ChartRole, service::ChartDivision};

/// One Role of the chart.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminChartRole {
    pub id: Uuid,
    pub position: AdminRolePosition,
    /// Keys stored for the Role. A system Role stores none and holds every key.
    pub permission_count: i64,
    pub account_count: i64,
    pub version: i32,
}

/// One Division with its Roles.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminChartDivision {
    pub id: Uuid,
    /// Absent for a top Division.
    pub parent_id: Option<Uuid>,
    pub name: String,
    /// `inactive` is a hidden Division.
    pub status: AdminDivisionState,
    pub is_system: bool,
    pub version: i32,
    /// By rank, a system Role first.
    pub roles: Vec<AdminChartRole>,
}

/// Every Division, sorted by name. At most 500, so the list has no cursor.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminOrganization {
    pub divisions: Vec<AdminChartDivision>,
}

impl From<ChartRole> for AdminChartRole {
    fn from(row: ChartRole) -> Self {
        Self {
            id: row.id,
            position: AdminRolePosition {
                id: row.position_id,
                name: row.position_name,
                rank: row.position_rank,
                is_cross_division: row.is_cross_division,
                is_system: row.is_system,
            },
            permission_count: row.permission_count,
            account_count: row.account_count,
            version: row.version,
        }
    }
}

impl From<ChartDivision> for AdminChartDivision {
    fn from(division: ChartDivision) -> Self {
        let row = division.row;
        Self {
            id: row.id,
            parent_id: row.parent_id,
            name: row.name,
            status: row.active.into(),
            is_system: row.is_system,
            version: row.version,
            roles: division.roles.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<Vec<ChartDivision>> for AdminOrganization {
    fn from(divisions: Vec<ChartDivision>) -> Self {
        Self {
            divisions: divisions.into_iter().map(Into::into).collect(),
        }
    }
}
