//! Row types read from the admin tables. Never returned to a client (H04); `dto.rs` maps them.
#![expect(dead_code, reason = "not every field of a locked row is read")]

use sqlx::{FromRow, types::time::OffsetDateTime};
use uuid::Uuid;

use platform::pagination::{SortKey, SortKind};

/// The status enum belongs to admin-auth; this module reads it through that module (A02).
pub(super) use crate::modules::admin::auth::AccountStatus;

/// Sort whitelist of the accounts list (D05, N8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AccountSortKey {
    Name,
    Email,
    CreatedAt,
}

impl SortKey for AccountSortKey {
    const KEYS: &'static [(&'static str, Self)] = &[
        ("name", Self::Name),
        ("email", Self::Email),
        ("created_at", Self::CreatedAt),
    ];

    fn column(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Email => "email",
            Self::CreatedAt => "created_at",
        }
    }

    fn kind(self) -> SortKind {
        match self {
            Self::Name | Self::Email => SortKind::Text,
            Self::CreatedAt => SortKind::Time,
        }
    }
}

/// One Role with its Division, its Position, and the number of Accounts on it.
#[derive(Debug, Clone)]
pub(super) struct RoleRow {
    pub id: Uuid,
    pub version: i32,
    pub division_id: Uuid,
    pub division_name: String,
    pub division_active: bool,
    pub position_id: Uuid,
    pub position_name: String,
    /// `None` for a system Position.
    pub position_rank: Option<i32>,
    pub is_cross_division: bool,
    pub is_system: bool,
    pub account_count: i64,
}

/// One Role as the chart shows it.
#[derive(Debug, Clone)]
pub(super) struct ChartRole {
    pub id: Uuid,
    pub division_id: Uuid,
    pub version: i32,
    pub position_id: Uuid,
    pub position_name: String,
    /// `None` for a system Position.
    pub position_rank: Option<i32>,
    pub is_cross_division: bool,
    pub is_system: bool,
    /// Stored keys of the registry. A system Role stores none.
    pub permission_count: i64,
    pub account_count: i64,
}

/// One Division. `parent_id` is `None` for a top Division.
#[derive(Debug, Clone)]
pub(super) struct DivisionRow {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub name: String,
    /// `false` for a hidden Division.
    pub active: bool,
    pub is_system: bool,
    pub version: i32,
}

/// One Position with the number of Roles that use it.
#[derive(Debug, Clone)]
pub(super) struct PositionRow {
    pub id: Uuid,
    pub name: String,
    /// `None` for a system Position.
    pub rank: Option<i32>,
    pub is_cross_division: bool,
    pub is_system: bool,
    pub version: i32,
    pub role_count: i64,
}

/// One `Account` with its Role, Position, Division, and live session count (AB12).
#[derive(Debug, Clone, FromRow)]
pub(super) struct AccountRow {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub status: AccountStatus,
    pub version: i32,
    pub locked: bool,
    pub password_reset_required: bool,
    pub mfa_enrolled: bool,
    pub division_id: Uuid,
    pub division_name: String,
    pub position_id: Uuid,
    pub position_name: String,
    pub role_id: Uuid,
    /// The Role is a system Role: it holds every key.
    pub all_permissions: bool,
    pub last_login_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub live_session_count: i64,
}

/// The locked row of an `Account` that a BR6 mutation reads before it writes.
#[derive(Debug, Clone, FromRow)]
pub(super) struct AccountLock {
    pub id: Uuid,
    pub status: AccountStatus,
    pub role_id: Uuid,
    pub email: String,
    pub name: String,
    pub version: i32,
}

/// Values for a new `Account`. The flag `password_reset_required` is always true (BR1).
#[derive(Debug, Clone)]
pub(super) struct NewAccount<'a> {
    pub id: Uuid,
    pub role_id: Uuid,
    pub email: &'a str,
    pub name: &'a str,
    pub password_hash: &'a str,
}

/// Filters of the accounts list. `q` is already trimmed and at most 100 characters (BR12).
#[derive(Debug, Clone, Default)]
pub(super) struct AccountFilter {
    pub q: Option<String>,
    pub status: Option<AccountStatus>,
    pub role_id: Option<Uuid>,
}
