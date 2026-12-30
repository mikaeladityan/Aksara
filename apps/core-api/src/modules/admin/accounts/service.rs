//! Admin accounts rules: Account management and the organization checks. Pure business logic: no
//! HTTP, no `Context` (A02, A04). Every mutation runs in one transaction with its audit row
//! (S02, D03). The BR6 mutations take the advisory lock first (N1).

use std::sync::Arc;

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{error::AdminAccountsError, model::AccountRow, repository};
use crate::permission::Actor;
use platform::{
    audit::{self, AuditEntry},
    pagination::{Cursor, Sort, SortKey},
    rate_limit::RateLimitStore,
};

mod access;
mod accounts;
mod divisions;
mod guards;
mod options;
mod organization;
mod positions;
mod registry;
mod roles;
#[cfg(test)]
mod roles_tests;
#[cfg(test)]
mod version_tests;

pub(super) use access::ResetPassword;
pub(super) use accounts::CreateAccount;
pub(super) use divisions::{DivisionChange, Visibility};
pub(super) use organization::ChartDivision;
pub(super) use positions::{NewPosition, PositionChange};
pub(super) use registry::permission_registry;
pub(super) use roles::RoleDetail;
#[cfg(test)]
mod test_support;

#[derive(Clone)]
pub(crate) struct AdminAccountsService {
    db: PgPool,
    limiter: Arc<dyn RateLimitStore>,
}

impl AdminAccountsService {
    pub(crate) fn new(db: PgPool, limiter: Arc<dyn RateLimitStore>) -> Self {
        Self { db, limiter }
    }
}

/// One audit row in the transaction of the change (S02, D03, N4).
async fn record(
    conn: &mut PgConnection,
    actor: &Actor,
    action: &str,
    entity_id: Uuid,
    payload: serde_json::Value,
) -> sqlx::Result<()> {
    let entry = AuditEntry::new(actor, action, entity_id).with_payload(payload);
    audit::record(&mut *conn, entry).await
}

/// BR5: an actor never acts on its own row through this module.
fn reject_own_account(actor: &Actor, target: Uuid) -> Result<(), AdminAccountsError> {
    if actor.user_id() == target {
        return Err(AdminAccountsError::OwnAccount);
    }
    Ok(())
}

fn require_row(row: Option<AccountRow>) -> Result<AccountRow, AdminAccountsError> {
    row.ok_or(AdminAccountsError::NotFound("account"))
}

/// Decodes the optional cursor of a list for this sort.
fn decode_cursor<K: SortKey>(
    raw: Option<&str>,
    sort: Sort<K>,
) -> Result<Option<Cursor>, AdminAccountsError> {
    Ok(raw.map(|raw| Cursor::decode(raw, sort)).transpose()?)
}

/// A name or a reason is trimmed; blank is a field error.
fn trimmed<'a>(value: &'a str, field: &'static str) -> Result<&'a str, AdminAccountsError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(AdminAccountsError::Invalid {
            field,
            code: "length",
        });
    }
    Ok(value)
}

/// The most characters of a Division or a Position name (OR2).
const MAX_ORG_NAME_CHARS: usize = 100;

/// OR2: a name has 1 to 100 characters after the trim.
fn org_name(value: &str) -> Result<&str, AdminAccountsError> {
    let name = trimmed(value, "name")?;
    if name.chars().count() > MAX_ORG_NAME_CHARS {
        return Err(AdminAccountsError::Invalid {
            field: "name",
            code: "length",
        });
    }
    Ok(name)
}

/// Maps a violation of `constraint` (unique or foreign key) to `to`; any other database error stays.
fn violation_as(
    error: sqlx::Error,
    constraint: &str,
    to: AdminAccountsError,
) -> AdminAccountsError {
    if repository::is_violation_of(&error, constraint) {
        to
    } else {
        error.into()
    }
}
