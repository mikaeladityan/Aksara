//! Row types of the Lembaga tables. Never returned to a client (H04); `dto.rs` maps them.

use sqlx::types::time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub(super) struct TenantRow {
    pub id: Uuid,
    pub name: String,
    pub kind: String,
    pub city_code: String,
    pub version: i32,
    pub created_at: OffsetDateTime,
}

/// One membership of the caller, with its Lembaga.
#[derive(Debug, Clone)]
pub(super) struct OwnTenantRow {
    pub id: Uuid,
    pub name: String,
    pub kind: String,
    pub city_code: String,
    pub roles: Vec<String>,
    /// The day of the deletion of a closed Lembaga (BR21).
    pub delete_after: Option<OffsetDateTime>,
}

#[derive(Debug, Clone)]
pub(super) struct NewTenant<'a> {
    pub id: Uuid,
    pub name: &'a str,
    pub kind: &'a str,
    pub city_code: &'a str,
}
