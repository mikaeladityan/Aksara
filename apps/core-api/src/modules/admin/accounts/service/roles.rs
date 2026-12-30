//! Role rules: the detail, create, delete, and the key set (OR1, OR4, OR5, OR6, OR8, OR9, OR10).

use serde_json::json;
use uuid::Uuid;

use super::{AdminAccountsService, record, trimmed, violation_as};
use crate::{
    modules::admin::accounts::{error::AdminAccountsError, model::RoleRow, repository},
    permission::{Actor, Permission},
};

/// A Role with its stored key list (sorted).
#[derive(Debug, Clone)]
pub(in crate::modules::admin::accounts) struct RoleDetail {
    pub row: RoleRow,
    pub keys: Vec<String>,
}

/// OR6: the keys the actor does not hold, stored or wanted. A stored key that is not an Admin key
/// is neither granted nor required (S20).
fn keys_not_held(actor: &Actor, before: &[String], wanted: &[String]) -> Vec<String> {
    wanted
        .iter()
        .filter(|k| !before.contains(k))
        .chain(before.iter().filter(|k| !wanted.contains(k)))
        .filter(|k| Permission::admin_from_key(k).is_some_and(|p| !actor.has(p)))
        .cloned()
        .collect()
}

/// The keys that `wanted` needs and does not hold: a write key is useless without its read key.
fn missing_prerequisites(wanted: &[String]) -> Vec<String> {
    let mut missing: Vec<String> = wanted
        .iter()
        .filter_map(|k| Permission::admin_from_key(k)?.prerequisite())
        .map(|p| p.key().to_owned())
        .filter(|k| !wanted.contains(k))
        .collect();
    missing.sort();
    missing.dedup();
    missing
}

/// The key set to store, sorted and without repeats. A key outside the registry or without its
/// prerequisite is refused (OR6).
fn checked_key_set(keys: &[String]) -> Result<Vec<String>, AdminAccountsError> {
    let mut wanted: Vec<String> = keys.to_vec();
    wanted.sort();
    wanted.dedup();
    let unknown: Vec<String> = wanted
        .iter()
        .filter(|k| Permission::admin_from_key(k).is_none())
        .cloned()
        .collect();
    if !unknown.is_empty() {
        return Err(AdminAccountsError::UnknownKey(unknown));
    }
    let missing = missing_prerequisites(&wanted);
    if !missing.is_empty() {
        return Err(AdminAccountsError::MissingPrerequisite(missing));
    }
    Ok(wanted)
}

/// The most Roles of the organization (OR1).
const MAX_ROLES: i64 = 2_000;

/// The name of a Role, computed and never stored.
fn role_name(division: &str, position: &str) -> String {
    format!("{division} \u{b7} {position}")
}

/// The errors of the checks, when a constraint finds what a check missed.
fn role_insert_error(error: sqlx::Error) -> AdminAccountsError {
    if repository::is_violation_of(&error, repository::ROLE_PAIR_UNIQUE) {
        AdminAccountsError::RoleExists
    } else if repository::is_violation_of(&error, repository::ROLE_DIVISION_FK) {
        AdminAccountsError::NotFound("division")
    } else if repository::is_violation_of(&error, repository::ROLE_POSITION_FK) {
        AdminAccountsError::NotFound("position")
    } else {
        error.into()
    }
}

fn require_role(row: Option<RoleRow>) -> Result<RoleRow, AdminAccountsError> {
    row.ok_or(AdminAccountsError::NotFound("role"))
}

impl AdminAccountsService {
    pub(in crate::modules::admin::accounts) async fn role(
        &self,
        id: Uuid,
    ) -> Result<RoleDetail, AdminAccountsError> {
        let row = require_role(repository::find_role(&self.db, id).await?)?;
        let keys = repository::role_keys(&self.db, id).await?;
        Ok(RoleDetail { row, keys })
    }

    /// Creates the Role of one active Division and one normal Position, with no key (OR5).
    pub(in crate::modules::admin::accounts) async fn create_role(
        &self,
        actor: &Actor,
        division_id: Uuid,
        position_id: Uuid,
    ) -> Result<RoleDetail, AdminAccountsError> {
        let id = Uuid::now_v7();
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let division = repository::lock_division(&mut tx, division_id)
            .await?
            .ok_or(AdminAccountsError::NotFound("division"))?;
        let position = repository::lock_position(&mut tx, position_id)
            .await?
            .ok_or(AdminAccountsError::NotFound("position"))?;
        if division.is_system || position.is_system {
            return Err(AdminAccountsError::SystemRecord);
        }
        if !division.active {
            return Err(AdminAccountsError::Inactive);
        }
        if repository::role_exists(&mut tx, division_id, position_id).await? {
            return Err(AdminAccountsError::RoleExists);
        }
        if repository::count_roles(&mut tx).await? >= MAX_ROLES {
            return Err(AdminAccountsError::LimitReached);
        }
        repository::insert_role(&mut tx, id, division_id, position_id)
            .await
            .map_err(role_insert_error)?;
        let payload = json!({
            "after": {
                "name": role_name(&division.name, &position.name),
                "division_id": division_id,
                "position_id": position_id,
            },
        });
        record(&mut tx, actor, "admin_accounts.role_create", id, payload).await?;
        let row = require_role(repository::find_role(&mut *tx, id).await?)?;
        tx.commit().await?;
        Ok(RoleDetail {
            row,
            keys: Vec::new(),
        })
    }

    /// Deletes a Role that no Account holds, when the actor holds its keys (OR4, AB7). The audit
    /// row keeps its name, pair, and keys.
    pub(in crate::modules::admin::accounts) async fn delete_role(
        &self,
        actor: &Actor,
        id: Uuid,
    ) -> Result<(), AdminAccountsError> {
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let target = repository::lock_role_chain(&mut tx, id)
            .await?
            .ok_or(AdminAccountsError::NotFound("role"))?;
        if target.is_system {
            return Err(AdminAccountsError::SystemRecord);
        }
        let row = require_role(repository::find_role(&mut *tx, id).await?)?;
        if row.account_count > 0 {
            return Err(AdminAccountsError::InUse);
        }
        let keys = repository::role_keys(&mut *tx, id).await?;
        // A delete removes the keys, so a create after it would strip keys the actor lacks.
        let not_held = keys_not_held(actor, &keys, &[]);
        if !not_held.is_empty() {
            return Err(AdminAccountsError::NotHeld {
                path: "permissions",
                keys: not_held,
            });
        }
        repository::delete_role(&mut tx, id)
            .await
            .map_err(|e| violation_as(e, repository::ACCOUNT_ROLE_FK, AdminAccountsError::InUse))?;
        let payload = json!({
            "before": {
                "name": role_name(&row.division_name, &row.position_name),
                "division_id": row.division_id,
                "division": row.division_name,
                "position_id": row.position_id,
                "position": row.position_name,
                "permissions": keys,
            },
        });
        record(&mut tx, actor, "admin_accounts.role_delete", id, payload).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Replaces the key set as a whole (OR6). Unknown keys are 422 before any write; a system Role
    /// is 409; keys the actor does not hold are 403. The same set writes nothing (OR9).
    pub(in crate::modules::admin::accounts) async fn set_role_permissions(
        &self,
        actor: &Actor,
        (id, version): (Uuid, i32),
        keys: &[String],
        reason: &str,
    ) -> Result<RoleDetail, AdminAccountsError> {
        let reason = trimmed(reason, "reason")?;
        let wanted = checked_key_set(keys)?;
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let target = repository::lock_role_chain(&mut tx, id)
            .await?
            .ok_or(AdminAccountsError::NotFound("role"))?;
        if target.is_system {
            return Err(AdminAccountsError::SystemRecord);
        }
        let row = require_role(repository::find_role(&mut *tx, id).await?)?;
        if row.version != version {
            return Err(AdminAccountsError::StaleVersion);
        }
        let before = repository::role_keys(&mut *tx, id).await?;
        // The actor adds and removes only keys it holds: a removal is a grant in reverse.
        let not_held = keys_not_held(actor, &before, &wanted);
        if !not_held.is_empty() {
            return Err(AdminAccountsError::NotHeld {
                path: "permissions",
                keys: not_held,
            });
        }
        let unchanged = before.len() == wanted.len() && wanted.iter().all(|k| before.contains(k));
        if unchanged {
            tx.commit().await?;
            return Ok(RoleDetail { row, keys: wanted });
        }
        repository::replace_role_keys(&mut tx, id, &wanted).await?;
        if !repository::bump_role_version(&mut tx, id, version).await? {
            return Err(AdminAccountsError::StaleVersion);
        }
        let payload = json!({
            "reason": reason,
            "before": { "permissions": before },
            "after": { "permissions": wanted },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.role_permissions",
            id,
            payload,
        )
        .await?;
        let row = require_role(repository::find_role(&mut *tx, id).await?)?;
        tx.commit().await?;
        Ok(RoleDetail { row, keys: wanted })
    }
}
