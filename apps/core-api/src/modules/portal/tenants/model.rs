//! Row types of the Lembaga tables. Never returned to a client (H04); `dto.rs` maps them.

use sqlx::types::time::OffsetDateTime;
use uuid::Uuid;

use platform::pagination::{Cursor, Sort, SortKey, SortKind, SortValue};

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

/// One member of the active Lembaga with the account data that the list shows. `name_key` is the
/// lower-case name, the value of the name sort.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(super) struct MemberRow {
    pub id: Uuid,
    pub account_id: Uuid,
    pub name: String,
    pub email: String,
    pub roles: Vec<String>,
    pub owner_slot: Option<i16>,
    pub version: i32,
    pub joined_at: OffsetDateTime,
    pub name_key: String,
}

/// Sorts of the member list (api.md → List query). The columns are of the inner query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MemberSort {
    Name,
    JoinedAt,
}

impl SortKey for MemberSort {
    const KEYS: &'static [(&'static str, Self)] =
        &[("name", Self::Name), ("joined_at", Self::JoinedAt)];

    fn column(self) -> &'static str {
        match self {
            Self::Name => "name_key",
            Self::JoinedAt => "joined_at",
        }
    }

    fn kind(self) -> SortKind {
        match self {
            Self::Name => SortKind::Text,
            Self::JoinedAt => SortKind::Time,
        }
    }
}

/// An open invitation of one Lembaga with the name of its inviter.
#[derive(Debug, Clone, sqlx::FromRow)]
pub(super) struct InvitationRow {
    pub id: Uuid,
    pub email: String,
    pub roles: Vec<String>,
    pub inviter_name: String,
    pub expires_at: OffsetDateTime,
}

/// One invitation of the caller. `live`: open, not expired, and its Lembaga is open.
#[derive(Debug, Clone)]
pub(super) struct OwnInvitationRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub tenant_name: String,
    pub kind: String,
    pub city_code: String,
    pub inviter_name: String,
    pub roles: Vec<String>,
    pub expires_at: OffsetDateTime,
    pub live: bool,
}

/// The one sort of the invitation list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InvitationSort {
    ExpiresAt,
}

impl SortKey for InvitationSort {
    const KEYS: &'static [(&'static str, Self)] = &[("expires_at", Self::ExpiresAt)];

    fn column(self) -> &'static str {
        "expires_at"
    }

    fn kind(self) -> SortKind {
        SortKind::Time
    }
}

/// Which part of the invitation list to read.
#[derive(Debug)]
pub(super) struct InvitationPage<'a> {
    pub sort: Sort<InvitationSort>,
    pub cursor: Option<&'a Cursor>,
    pub limit: u16,
}

/// A new invitation before its insert.
#[derive(Debug)]
pub(super) struct NewInvitation<'a> {
    pub id: Uuid,
    pub email: &'a str,
    pub roles: &'a [String],
    pub invited_by: Uuid,
}

/// Which part of the member list to read.
#[derive(Debug)]
pub(super) struct MemberPage<'a> {
    pub role: Option<&'a str>,
    pub sort: Sort<MemberSort>,
    pub cursor: Option<&'a Cursor>,
    pub limit: u16,
}

/// The new roles of one member, at the version that the person read.
#[derive(Debug)]
pub(super) struct NewRoles<'a> {
    pub member_id: Uuid,
    pub roles: &'a [String],
    pub owner_slot: Option<i16>,
    pub version: i32,
}

impl MemberRow {
    pub fn sort_value(&self, key: MemberSort) -> SortValue {
        match key {
            MemberSort::Name => SortValue::Text(self.name_key.clone()),
            MemberSort::JoinedAt => SortValue::Time(self.joined_at),
        }
    }
}
