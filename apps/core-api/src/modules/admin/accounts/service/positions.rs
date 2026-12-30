//! Position rules: the ranked list, create, edit, order, and delete (OR1, OR2, OR4, OR7 to OR10).
//! Every write takes the structure lock first (D14).

use std::collections::HashMap;

use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{AdminAccountsService, org_name, record, violation_as};
use crate::{
    modules::admin::accounts::{error::AdminAccountsError, model::PositionRow, repository},
    permission::Actor,
};

/// The most Positions of the organization (OR1).
const MAX_POSITIONS: i64 = 100;

/// Fields of `POST /admin/positions`.
#[derive(Debug, Clone, Copy)]
pub(in crate::modules::admin::accounts) struct NewPosition<'a> {
    pub name: &'a str,
    pub is_cross_division: bool,
}

/// Fields of `PATCH /admin/positions/{id}`. `None` keeps the stored value.
#[derive(Debug, Clone, Copy)]
pub(in crate::modules::admin::accounts) struct PositionChange<'a> {
    /// The `version` the caller read (OR9).
    pub version: i32,
    pub name: Option<&'a str>,
    pub is_cross_division: Option<bool>,
}

async fn stored_position(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<PositionRow, AdminAccountsError> {
    repository::find_position(conn, id)
        .await?
        .ok_or(AdminAccountsError::NotFound("position"))
}

fn name_as_taken(error: sqlx::Error) -> AdminAccountsError {
    violation_as(
        error,
        repository::POSITION_NAME_UNIQUE,
        AdminAccountsError::NameTaken,
    )
}

/// The audit payload of an edit: only the fields that change.
fn change_payload(
    current: &PositionRow,
    name: Option<&str>,
    is_cross_division: Option<bool>,
) -> serde_json::Value {
    let mut before = serde_json::Map::new();
    let mut after = serde_json::Map::new();
    if let Some(name) = name {
        before.insert("name".to_owned(), json!(current.name));
        after.insert("name".to_owned(), json!(name));
    }
    if let Some(flag) = is_cross_division {
        before.insert(
            "is_cross_division".to_owned(),
            json!(current.is_cross_division),
        );
        after.insert("is_cross_division".to_owned(), json!(flag));
    }
    json!({ "before": before, "after": after })
}

impl AdminAccountsService {
    /// Every Position by rank, the system one last.
    pub(in crate::modules::admin::accounts) async fn list_positions(
        &self,
    ) -> Result<Vec<PositionRow>, AdminAccountsError> {
        Ok(repository::list_positions(&self.db).await?)
    }

    /// Creates a Position at the last rank (OR7).
    pub(in crate::modules::admin::accounts) async fn create_position(
        &self,
        actor: &Actor,
        input: NewPosition<'_>,
    ) -> Result<PositionRow, AdminAccountsError> {
        let name = org_name(input.name)?;
        let id = Uuid::now_v7();
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        if repository::count_positions(&mut tx).await? >= MAX_POSITIONS {
            return Err(AdminAccountsError::LimitReached);
        }
        repository::insert_position(&mut tx, id, name, input.is_cross_division)
            .await
            .map_err(name_as_taken)?;
        let row = stored_position(&mut tx, id).await?;
        let payload = json!({
            "after": { "name": name, "rank": row.rank, "is_cross_division": row.is_cross_division },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.position_create",
            id,
            payload,
        )
        .await?;
        tx.commit().await?;
        Ok(row)
    }

    /// Edits name and "Lintas divisi" at the `version` that the caller read. An edit that changes
    /// nothing writes nothing (OR9).
    pub(in crate::modules::admin::accounts) async fn update_position(
        &self,
        actor: &Actor,
        id: Uuid,
        input: PositionChange<'_>,
    ) -> Result<PositionRow, AdminAccountsError> {
        let name = input.name.map(org_name).transpose()?;
        if name.is_none() && input.is_cross_division.is_none() {
            return Err(AdminAccountsError::Invalid {
                field: "name",
                code: "required",
            });
        }
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let current = stored_position(&mut tx, id).await?;
        if current.is_system {
            return Err(AdminAccountsError::SystemRecord);
        }
        if current.version != input.version {
            return Err(AdminAccountsError::StaleVersion);
        }
        let name = name.filter(|n| *n != current.name);
        let flag = input
            .is_cross_division
            .filter(|f| *f != current.is_cross_division);
        if name.is_none() && flag.is_none() {
            tx.commit().await?;
            return Ok(current);
        }
        let written = repository::update_position(&mut tx, id, input.version, name, flag)
            .await
            .map_err(name_as_taken)?;
        if !written {
            return Err(AdminAccountsError::StaleVersion);
        }
        let payload = change_payload(&current, name, flag);
        record(
            &mut tx,
            actor,
            "admin_accounts.position_update",
            id,
            payload,
        )
        .await?;
        let row = stored_position(&mut tx, id).await?;
        tx.commit().await?;
        Ok(row)
    }

    /// Ranks the normal Positions in the order of `order`: `(id, version)` of each of them once
    /// (OR7). Another set or an old `version` is `OrderStale`, so an old list never wins (D12). The
    /// order that they already have writes nothing.
    pub(in crate::modules::admin::accounts) async fn set_position_order(
        &self,
        actor: &Actor,
        order: &[(Uuid, i32)],
    ) -> Result<Vec<PositionRow>, AdminAccountsError> {
        let ids: Vec<Uuid> = order.iter().map(|(id, _)| *id).collect();
        let versions: HashMap<Uuid, i32> = order.iter().copied().collect();
        if versions.len() != order.len() {
            return Err(AdminAccountsError::Invalid {
                field: "positions",
                code: "duplicate",
            });
        }
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let mut rows = repository::list_positions(&mut *tx).await?;
        rows.retain(|row| !row.is_system);
        let current = rows.len() == order.len()
            && rows
                .iter()
                .all(|row| versions.get(&row.id) == Some(&row.version));
        if !current {
            return Err(AdminAccountsError::OrderStale);
        }
        let old: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
        if old != ids {
            repository::set_position_order(&mut tx, &ids).await?;
            let names = |order: &[Uuid]| -> Vec<&str> {
                order
                    .iter()
                    .filter_map(|id| rows.iter().find(|row| row.id == *id))
                    .map(|row| row.name.as_str())
                    .collect()
            };
            let payload = json!({
                "before": { "ids": old, "order": names(&old) },
                "after": { "ids": ids, "order": names(&ids) },
            });
            // The order is one change of the whole list, so no single Position is its entity.
            record(
                &mut tx,
                actor,
                "admin_accounts.position_order",
                Uuid::nil(),
                payload,
            )
            .await?;
        }
        let rows = repository::list_positions(&mut *tx).await?;
        tx.commit().await?;
        Ok(rows)
    }

    /// Deletes a Position that no Role uses and closes the gap of its rank (OR4, OR7).
    pub(in crate::modules::admin::accounts) async fn delete_position(
        &self,
        actor: &Actor,
        id: Uuid,
    ) -> Result<(), AdminAccountsError> {
        let mut tx = self.db.begin().await?;
        repository::lock_structure(&mut tx).await?;
        let current = stored_position(&mut tx, id).await?;
        let Some(rank) = current.rank.filter(|_| !current.is_system) else {
            return Err(AdminAccountsError::SystemRecord);
        };
        if current.role_count > 0 {
            return Err(AdminAccountsError::InUse);
        }
        // The delete moves the ranks below it, so the audit row holds the whole order (OR10).
        let order: Vec<String> = repository::list_positions(&mut *tx)
            .await?
            .into_iter()
            .filter(|row| !row.is_system)
            .map(|row| row.name)
            .collect();
        repository::delete_position(&mut tx, id)
            .await
            .map_err(|e| {
                violation_as(e, repository::ROLE_POSITION_FK, AdminAccountsError::InUse)
            })?;
        repository::close_rank_gap(&mut tx, rank).await?;
        let payload = json!({
            "before": {
                "name": current.name,
                "rank": rank,
                "is_cross_division": current.is_cross_division,
                "order": &order,
            },
            "after": { "order": order.iter().filter(|n| **n != current.name).collect::<Vec<_>>() },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.position_delete",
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
    use sqlx::PgPool;

    use super::super::test_support::{service, super_actor};
    use crate::modules::admin::auth::test_support::seed_role;
    use platform::test_support::{count_queries, one_connection_pool};

    #[sqlx::test]
    async fn the_position_list_runs_the_same_statements_for_1_and_20_positions(pool: PgPool) {
        // T09, D09. One warmed connection: a cold one adds enum type lookups.
        let one = one_connection_pool(&pool).await;
        let svc = service(&one);
        super_actor(&pool, "root@example.com").await;
        seed_role(&pool, "Exam", "Proctor").await;
        svc.list_positions().await.unwrap(); // warm up

        let (first, few) = count_queries(svc.list_positions()).await;
        for n in 0..19 {
            seed_role(&pool, "Exam", &format!("Level {n}")).await;
        }
        let (second, many) = count_queries(svc.list_positions()).await;

        // The system records and the first four Positions are there before "Proctor".
        assert_eq!((first.unwrap().len(), second.unwrap().len()), (6, 25));
        assert_eq!(few, many);
    }
}
