//! The organization chart: every Division with its Roles, in one snapshot and a fixed number of
//! statements (AB5).

use std::collections::HashMap;

use uuid::Uuid;

use super::AdminAccountsService;
use crate::{
    modules::admin::accounts::{
        error::AdminAccountsError,
        model::{ChartRole, DivisionRow},
        repository,
    },
    permission::Permission,
};
use platform::db::begin_list_read;

/// One Division of the chart with its Roles, by rank.
#[derive(Debug, Clone)]
pub(in crate::modules::admin::accounts) struct ChartDivision {
    pub row: DivisionRow,
    pub roles: Vec<ChartRole>,
}

impl AdminAccountsService {
    /// Every Division sorted by name, the hidden ones included. OR1 limits the size (D10).
    pub(in crate::modules::admin::accounts) async fn organization(
        &self,
    ) -> Result<Vec<ChartDivision>, AdminAccountsError> {
        let keys: Vec<String> = Permission::ADMIN
            .iter()
            .map(|p| p.key().to_owned())
            .collect();
        let mut tx = begin_list_read(&self.db).await?;
        let divisions = repository::list_divisions(&mut *tx).await?;
        let roles = repository::list_chart_roles(&mut *tx, &keys).await?;
        tx.commit().await?;
        let mut by_division: HashMap<Uuid, Vec<ChartRole>> = HashMap::new();
        for role in roles {
            by_division.entry(role.division_id).or_default().push(role);
        }
        Ok(divisions
            .into_iter()
            .map(|row| ChartDivision {
                roles: by_division.remove(&row.id).unwrap_or_default(),
                row,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::super::test_support::{service, super_actor};
    use crate::modules::admin::auth::test_support::seed_role;
    use platform::test_support::{count_queries, one_connection_pool};

    #[sqlx::test]
    async fn the_chart_runs_the_same_statements_for_1_and_20_divisions(pool: PgPool) {
        // AB5, T09, D09. One warmed connection: a cold one adds enum type lookups.
        let one = one_connection_pool(&pool).await;
        let svc = service(&one);
        super_actor(&pool, "root@example.com").await;
        seed_role(&pool, "Exam", "Proctor").await;
        svc.organization().await.unwrap(); // warm up

        let (first, few) = count_queries(svc.organization()).await;
        for n in 0..19 {
            seed_role(&pool, &format!("Division {n}"), "Proctor").await;
        }
        let (second, many) = count_queries(svc.organization()).await;

        let sizes = [first.unwrap(), second.unwrap()]
            .map(|chart| (chart.len(), chart.iter().map(|d| d.roles.len()).sum()));
        // "System" and "Exam", then 19 more.
        assert_eq!(sizes, [(2, 2_usize), (21, 21)]);
        assert_eq!(few, many);
    }
}
