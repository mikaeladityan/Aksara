//! DTOs of the Accounts.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::Validate;

use super::{AdminOrgRef, version_or_invalid};
use crate::modules::admin::{
    accounts::model::{AccountRow, AccountSortKey, AccountStatus},
    auth::AdminRoleRef,
};
use platform::{pagination::AdminSortDir, redact::redacted_debug, search::validate_search};

// The bodies that carry the operator password print `Name { *** }` (S03, ADR 0010 → Decision 4).
redacted_debug!(AdminCreateAccountRequest, AdminPasswordResetRequest);

/// Lifecycle of an `Account`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdminAccountState {
    Active,
    Suspended,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdminAccountSort {
    Name,
    Email,
    CreatedAt,
}

/// Query of `GET /admin/accounts`.
#[derive(Debug, Deserialize, Validate, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct AdminAccountListQuery {
    /// 3 to 100 characters with a run of 3 letters or digits (BR12a), matched on name and email.
    #[validate(length(min = 3, max = 100), custom(function = "validate_search"))]
    pub q: Option<String>,
    pub status: Option<AdminAccountState>,
    pub role_id: Option<Uuid>,
    /// Default `name`.
    pub sort: Option<AdminAccountSort>,
    /// Default `asc`.
    pub dir: Option<AdminSortDir>,
    #[validate(length(max = 512))]
    pub cursor: Option<String>,
    /// 1 to 100, default 20.
    #[validate(range(min = 1, max = 100))]
    pub limit: Option<u16>,
}

/// One Account with its Role, Position, Division, and live session count.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminAccountDto {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub status: AdminAccountState,
    /// Starts at 1 and adds 1 on every change of name, email, Role, or status. A save names the one it
    /// read (BR24).
    pub version: i32,
    /// True while a login lockout is active.
    pub locked: bool,
    /// True until the Account changes the operator password (BR2).
    pub password_reset_required: bool,
    /// True when the Account has confirmed its authenticator app.
    pub mfa_enrolled: bool,
    pub role: AdminRoleRef,
    pub division: AdminOrgRef,
    pub position: AdminOrgRef,
    /// True when the Role is a system Role, which holds every key: a change to this Account needs a Super Admin
    /// actor (BR8).
    pub all_permissions: bool,
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_login_at: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub live_session_count: i64,
}

/// A page of Accounts.
#[derive(Debug, Serialize, ToSchema)]
pub struct AdminAccountList {
    pub items: Vec<AdminAccountDto>,
    /// Opaque cursor of the next page; absent on the last page.
    pub next_cursor: Option<String>,
}

/// Body of `POST /admin/accounts` (BR1).
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminCreateAccountRequest {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    #[validate(email, length(min = 3, max = 254))]
    pub email: String,
    /// First password, 12 to 128 characters, no composition rule. The Account must change it.
    #[validate(length(min = 12, max = 128))]
    pub password: String,
    pub role_id: Uuid,
}

/// Body of `PATCH /admin/accounts/{id}`. At least one field.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminUpdateAccountRequest {
    /// The `version` the caller read. A value that is not the stored one is 409 `stale_version` (BR24).
    #[serde(default, deserialize_with = "version_or_invalid")]
    #[schema(required = true, minimum = 1)]
    #[validate(range(min = 1))]
    pub version: i32,
    #[validate(length(min = 1, max = 120))]
    pub name: Option<String>,
    #[validate(email, length(min = 3, max = 254))]
    pub email: Option<String>,
}

/// Body of `POST /admin/accounts/{id}/role`.
#[derive(Debug, Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminMoveAccountRequest {
    /// The `version` the caller read. A value that is not the stored one is 409 `stale_version` (BR24).
    #[serde(default, deserialize_with = "version_or_invalid")]
    #[schema(required = true, minimum = 1)]
    #[validate(range(min = 1))]
    pub version: i32,
    pub role_id: Uuid,
    #[validate(length(min = 3, max = 500))]
    pub reason: String,
}

/// Body of `POST /admin/accounts/{id}/password-reset` (BR3).
#[derive(Deserialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdminPasswordResetRequest {
    /// Temporary password, 12 to 128 characters. Never returned.
    #[validate(length(min = 12, max = 128))]
    pub password: String,
    #[validate(length(min = 3, max = 500))]
    pub reason: String,
}

impl From<AdminAccountSort> for AccountSortKey {
    fn from(key: AdminAccountSort) -> Self {
        match key {
            AdminAccountSort::Name => Self::Name,
            AdminAccountSort::Email => Self::Email,
            AdminAccountSort::CreatedAt => Self::CreatedAt,
        }
    }
}

impl From<AdminAccountState> for AccountStatus {
    fn from(state: AdminAccountState) -> Self {
        match state {
            AdminAccountState::Active => Self::Active,
            AdminAccountState::Suspended => Self::Suspended,
        }
    }
}

impl From<AccountStatus> for AdminAccountState {
    fn from(status: AccountStatus) -> Self {
        match status {
            AccountStatus::Active => Self::Active,
            AccountStatus::Suspended => Self::Suspended,
        }
    }
}

impl From<AccountRow> for AdminAccountDto {
    fn from(row: AccountRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            email: row.email,
            status: row.status.into(),
            version: row.version,
            locked: row.locked,
            password_reset_required: row.password_reset_required,
            mfa_enrolled: row.mfa_enrolled,
            role: AdminRoleRef { id: row.role_id },
            division: AdminOrgRef {
                id: row.division_id,
                name: row.division_name,
            },
            position: AdminOrgRef {
                id: row.position_id,
                name: row.position_name,
            },
            all_permissions: row.all_permissions,
            last_login_at: row.last_login_at,
            created_at: row.created_at,
            live_session_count: row.live_session_count,
        }
    }
}
