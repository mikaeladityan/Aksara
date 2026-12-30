//! Division rules: create, rename or move, hide, show, and delete (OR1 to OR4, OR8 to OR10). Every
//! write takes the structure lock first (D14), so the tree that it reads does not change.

use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{AdminAccountsService, org_name, record, trimmed, violation_as};
use crate::{
    modules::admin::accounts::{error::AdminAccountsError, model::DivisionRow, repository},
    permission::Actor,
};

/// The most Divisions of the organization, and the deepest tree (OR1).
const MAX_DIVISIONS: usize = 500;
const MAX_DEPTH: usize = 10;

/// Fields of `PATCH /admin/divisions/{id}`. `None` keeps the stored value; `Some(None)` for
/// `parent_id` moves to the top.
#[derive(Debug, Clone, Copy)]
pub(in crate::modules::admin::accounts) struct DivisionChange<'a> {
    /// The `version` the caller read (OR9).
    pub version: i32,
    pub name: Option<&'a str>,
    pub parent_id: Option<Option<Uuid>>,
}

/// Which way a hide or a show goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::modules::admin::accounts) enum Visibility {
    Shown,
    Hidden,
}

fn parent_of(tree: &[DivisionRow], id: Uuid) -> Option<Uuid> {
    tree.iter().find(|d| d.id == id).and_then(|d| d.parent_id)
}

/// `id` and every Division above it. The bound stops the walk if a cycle ever existed.
fn lineage(tree: &[DivisionRow], id: Uuid) -> Vec<Uuid> {
    std::iter::successors(Some(id), |&current| parent_of(tree, current))
        .take(MAX_DEPTH + 1)
        .collect()
}

/// The levels of the subtree of `id`; 1 for a leaf.
fn height(tree: &[DivisionRow], id: Uuid) -> usize {
    tree.iter()
        .filter(|d| d.id != id && lineage(tree, d.id).contains(&id))
        .map(|d| {
            let below = lineage(tree, d.id);
            below.iter().position(|a| *a == id).unwrap_or(0) + 1
        })
        .max()
        .unwrap_or(1)
}

/// The checks of a parent that a Division is created in or moved to (OR3, OR8).
fn check_parent(tree: &[DivisionRow], parent: Uuid) -> Result<(), AdminAccountsError> {
    let row = tree
        .iter()
        .find(|d| d.id == parent)
        .ok_or(AdminAccountsError::NotFound("division"))?;
    if row.is_system {
        return Err(AdminAccountsError::SystemRecord);
    }
    if !row.active {
        return Err(AdminAccountsError::Inactive);
    }
    Ok(())
}

/// OR1: a move keeps the tree free of a cycle and within its depth, the moved subtree included.
fn check_move(tree: &[DivisionRow], id: Uuid, target: Uuid) -> Result<(), AdminAccountsError> {
    check_parent(tree, target)?;
    let above = lineage(tree, target);
    if above.contains(&id) {
        return Err(AdminAccountsError::DivisionCycle);
    }
    if above.len() + height(tree, id) > MAX_DEPTH {
        return Err(AdminAccountsError::LimitReached);
    }
    Ok(())
}

/// The audit payload of an edit: only the fields that change.
fn change_payload(before: &DivisionRow, after: &DivisionRow) -> serde_json::Value {
    let mut old = serde_json::Map::new();
    let mut new = serde_json::Map::new();
    if before.name != after.name {
        old.insert("name".to_owned(), json!(before.name));
        new.insert("name".to_owned(), json!(after.name));
    }
    if before.parent_id != after.parent_id {
        old.insert("parent_id".to_owned(), json!(before.parent_id));
        new.insert("parent_id".to_owned(), json!(after.parent_id));
    }
    json!({ "before": old, "after": new })
}

fn name_as_taken(error: sqlx::Error) -> AdminAccountsError {
    violation_as(
        error,
        repository::DIVISION_NAME_UNIQUE,
        AdminAccountsError::NameTaken,
    )
}

/// The Division to change, locked. 404 first, then `system_record`.
async fn locked_division(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<DivisionRow, AdminAccountsError> {
    let row = repository::lock_division(conn, id)
        .await?
        .ok_or(AdminAccountsError::NotFound("division"))?;
    if row.is_system {
        return Err(AdminAccountsError::SystemRecord);
    }
    Ok(row)
}

fn status_name(active: bool) -> &'static str {
    if active { "active" } else { "inactive" }
}

impl AdminAccountsService {
    /// Creates a Division at the top or below an active normal parent (OR1 to OR3).
    pub(in crate::modules::admin::accounts) async fn create_division(
        &self,
        actor: &Actor,
        name: &str,
        parent_id: Option<Uuid>,
    ) -> Result<DivisionRow, AdminAccountsError> {
        let name = org_name(name)?;
        let id = Uuid::now_v7();
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let tree = repository::list_divisions(&mut *tx).await?;
        if let Some(parent) = parent_id {
            check_parent(&tree, parent)?;
            if lineage(&tree, parent).len() >= MAX_DEPTH {
                return Err(AdminAccountsError::LimitReached);
            }
        }
        if tree.len() >= MAX_DIVISIONS {
            return Err(AdminAccountsError::LimitReached);
        }
        repository::insert_division(&mut tx, id, name, parent_id)
            .await
            .map_err(name_as_taken)?;
        let payload = json!({ "after": { "name": name, "parent_id": parent_id } });
        record(
            &mut tx,
            actor,
            "admin_accounts.division_create",
            id,
            payload,
        )
        .await?;
        tx.commit().await?;
        Ok(DivisionRow {
            id,
            parent_id,
            name: name.to_owned(),
            active: true,
            is_system: false,
            version: 1,
        })
    }

    /// Renames or moves at the `version` that the caller read (OR1, OR2, OR9). An edit that
    /// changes nothing writes nothing.
    pub(in crate::modules::admin::accounts) async fn update_division(
        &self,
        actor: &Actor,
        id: Uuid,
        input: DivisionChange<'_>,
    ) -> Result<DivisionRow, AdminAccountsError> {
        let name = input.name.map(org_name).transpose()?;
        if name.is_none() && input.parent_id.is_none() {
            return Err(AdminAccountsError::Invalid {
                field: "name",
                code: "required",
            });
        }
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let current = locked_division(&mut tx, id).await?;
        if current.version != input.version {
            return Err(AdminAccountsError::StaleVersion);
        }
        let name = name.filter(|n| *n != current.name);
        let parent = input.parent_id.filter(|p| *p != current.parent_id);
        if name.is_none() && parent.is_none() {
            tx.commit().await?;
            return Ok(current);
        }
        if let Some(Some(target)) = parent {
            check_move(&repository::list_divisions(&mut *tx).await?, id, target)?;
        }
        let next = DivisionRow {
            name: name.map_or_else(|| current.name.clone(), str::to_owned),
            parent_id: parent.unwrap_or(current.parent_id),
            version: current.version + 1,
            ..current.clone()
        };
        let written =
            repository::update_division(&mut tx, id, input.version, &next.name, next.parent_id)
                .await
                .map_err(name_as_taken)?;
        if !written {
            return Err(AdminAccountsError::StaleVersion);
        }
        let payload = change_payload(&current, &next);
        record(
            &mut tx,
            actor,
            "admin_accounts.division_update",
            id,
            payload,
        )
        .await?;
        tx.commit().await?;
        Ok(next)
    }

    /// Hides or shows a Division, with a reason (OR3). The row lock comes before the checks, so an
    /// `Account` create or move (which locks the same row) cannot slip between them.
    pub(in crate::modules::admin::accounts) async fn set_division_visibility(
        &self,
        actor: &Actor,
        id: Uuid,
        to: Visibility,
        reason: &str,
    ) -> Result<DivisionRow, AdminAccountsError> {
        let reason = trimmed(reason, "reason")?;
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let current = locked_division(&mut tx, id).await?;
        let active = to == Visibility::Shown;
        if current.active == active {
            return Err(AdminAccountsError::InvalidState(if active {
                "the Division is not hidden"
            } else {
                "the Division is already hidden"
            }));
        }
        let tree = repository::list_divisions(&mut *tx).await?;
        if active {
            if let Some(parent) = current.parent_id {
                check_parent(&tree, parent)?;
            }
        } else {
            if tree.iter().any(|d| d.parent_id == Some(id) && d.active) {
                return Err(AdminAccountsError::HasChildren);
            }
            if repository::division_has_accounts(&mut tx, id).await? {
                return Err(AdminAccountsError::HasAccounts);
            }
        }
        if !repository::set_division_status(&mut tx, id, active).await? {
            return Err(AdminAccountsError::StaleVersion);
        }
        let action = if active {
            "admin_accounts.division_show"
        } else {
            "admin_accounts.division_hide"
        };
        let payload = json!({
            "reason": reason,
            "before": { "status": status_name(current.active) },
            "after": { "status": status_name(active) },
        });
        record(&mut tx, actor, action, id, payload).await?;
        tx.commit().await?;
        Ok(DivisionRow {
            active,
            version: current.version + 1,
            ..current
        })
    }

    /// Deletes a Division without a sub-Division and without a Role (OR4). The audit row keeps
    /// its values.
    pub(in crate::modules::admin::accounts) async fn delete_division(
        &self,
        actor: &Actor,
        id: Uuid,
    ) -> Result<(), AdminAccountsError> {
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let current = locked_division(&mut tx, id).await?;
        let tree = repository::list_divisions(&mut *tx).await?;
        if tree.iter().any(|d| d.parent_id == Some(id))
            || repository::division_has_roles(&mut tx, id).await?
        {
            return Err(AdminAccountsError::InUse);
        }
        repository::delete_division(&mut tx, id)
            .await
            .map_err(|e| {
                let e = violation_as(e, repository::DIVISION_PARENT_FK, AdminAccountsError::InUse);
                match e {
                    AdminAccountsError::Db(inner) => violation_as(
                        inner,
                        repository::ROLE_DIVISION_FK,
                        AdminAccountsError::InUse,
                    ),
                    other => other,
                }
            })?;
        let payload = json!({
            "before": {
                "name": current.name,
                "parent_id": current.parent_id,
                "status": status_name(current.active),
            },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.division_delete",
            id,
            payload,
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::{height, lineage};
    use crate::modules::admin::accounts::model::DivisionRow;

    fn division(id: u128, parent: Option<u128>) -> DivisionRow {
        DivisionRow {
            id: Uuid::from_u128(id),
            parent_id: parent.map(Uuid::from_u128),
            name: format!("D{id}"),
            active: true,
            is_system: false,
            version: 1,
        }
    }

    /// 1 over 2 over 3 and 4; 5 alone.
    fn tree() -> Vec<DivisionRow> {
        vec![
            division(1, None),
            division(2, Some(1)),
            division(3, Some(2)),
            division(4, Some(2)),
            division(5, None),
        ]
    }

    #[test]
    fn lineage_is_the_division_and_every_one_above_it() {
        let ids: Vec<u128> = lineage(&tree(), Uuid::from_u128(3))
            .iter()
            .map(Uuid::as_u128)
            .collect();

        assert_eq!(ids, [3, 2, 1]);
    }

    #[test]
    fn height_counts_the_levels_of_a_subtree() {
        let got: Vec<usize> = (1..=5)
            .map(|id| height(&tree(), Uuid::from_u128(id)))
            .collect();

        assert_eq!(got, [3, 2, 1, 1, 1]);
    }

    #[test]
    fn a_stored_cycle_ends_the_walk() {
        let looped = vec![division(1, Some(2)), division(2, Some(1))];

        assert_eq!(lineage(&looped, Uuid::from_u128(1)).len(), 11);
    }
}
