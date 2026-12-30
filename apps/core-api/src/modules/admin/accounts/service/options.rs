//! The choices that forms of other modules read (BR25, S27).

use std::time::Duration;

use super::AdminAccountsService;
use crate::{
    modules::admin::accounts::{error::AdminAccountsError, repository},
    permission::Actor,
};
use platform::{
    db::begin_list_read,
    options::{OptionDto, OptionFilter},
    rate_limit::RateLimit,
};

/// Requests per Account and minute, for the choices together (S15). A person who types stays far below.
const OPTIONS_LIMIT: u32 = 300;
const OPTIONS_WINDOW: Duration = Duration::from_secs(60);
const OPTIONS_SCOPE: &str = "admin_options";

impl AdminAccountsService {
    async fn count_options_request(&self, actor: &Actor) -> Result<(), AdminAccountsError> {
        let id = actor.user_id().to_string();
        match self
            .limiter
            .hit(OPTIONS_SCOPE, &id, OPTIONS_LIMIT, OPTIONS_WINDOW)
            .await?
        {
            RateLimit::Allowed => Ok(()),
            RateLimit::Blocked { retry_after_secs } => {
                Err(AdminAccountsError::RateLimited { retry_after_secs })
            }
        }
    }

    /// Roles of active Divisions. Only a Super Admin sees a system Role: nobody else may assign it (BR8).
    pub(in crate::modules::admin::accounts) async fn role_options(
        &self,
        actor: &Actor,
        filter: &OptionFilter,
    ) -> Result<Vec<OptionDto>, AdminAccountsError> {
        self.count_options_request(actor).await?;
        let mut tx = begin_list_read(&self.db).await?;
        let with_super = actor.is_system()
            || repository::holds_all_permissions(&mut tx, actor.user_id()).await?;
        let rows = repository::role_options(&mut tx, filter, with_super).await?;
        tx.commit().await?;
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use sqlx::PgPool;

    use super::*;
    use crate::{
        modules::admin::{
            accounts::{error::AdminAccountsError as E, service::test_support::*},
            auth::test_support::{BrokenStore, seed_role},
        },
        permission::Permission,
    };
    use platform::test_support::{count_queries, one_connection_pool};

    fn labels(rows: &[OptionDto]) -> Vec<&str> {
        rows.iter().map(|row| row.label.as_str()).collect()
    }

    fn search(q: &str) -> OptionFilter {
        OptionFilter::Search(q.to_owned())
    }

    async fn child(pool: &PgPool, name: &str, parent: &str) {
        sqlx::query(
            "UPDATE admin_divisions SET parent_id = (SELECT id FROM admin_divisions WHERE name = $2)
              WHERE name = $1",
        )
        .bind(name)
        .bind(parent)
        .execute(pool)
        .await
        .unwrap();
    }

    #[sqlx::test]
    async fn options_leave_out_hidden_divisions_and_show_the_path_of_the_parents(pool: PgPool) {
        // BR25
        let svc = service(&pool);
        let (root, _) = super_actor(&pool, "root@example.com").await;
        let top = seed_role(&pool, "Keuangan", "Kepala").await;
        let cashier = seed_role(&pool, "Kas", "Kasir").await;
        let closed = seed_role(&pool, "Arsip", "Juru Arsip").await;
        child(&pool, "Kas", "Keuangan").await;
        sqlx::query("UPDATE admin_divisions SET status = 'inactive' WHERE name = 'Arsip'")
            .execute(&pool)
            .await
            .unwrap();

        let by_position = svc.role_options(&root, &search("kasi")).await.unwrap();
        let by_division = svc.role_options(&root, &search("keuang")).await.unwrap();
        let by_ids = svc
            .role_options(&root, &OptionFilter::Ids(vec![top, cashier, closed]))
            .await
            .unwrap();
        let wildcard = svc.role_options(&root, &search("%euan")).await.unwrap();

        assert_eq!(
            by_position,
            [OptionDto {
                id: cashier,
                label: "Kas · Kasir".to_owned(),
                hint: Some("Keuangan".to_owned()),
            }]
        );
        assert_eq!(labels(&by_division), ["Keuangan · Kepala"]);
        assert_eq!(by_division[0].hint, None);
        assert_eq!(labels(&by_ids), ["Kas · Kasir", "Keuangan · Kepala"]);
        assert!(wildcard.is_empty());
    }

    #[sqlx::test]
    async fn only_a_super_admin_sees_a_system_role(pool: PgPool) {
        let svc = service(&pool);
        let (root, super_seed) = super_actor(&pool, "root@example.com").await;
        let (operator, _) =
            limited_actor(&pool, "op@example.com", &[Permission::AdminAccountsWrite]).await;
        let by_id = OptionFilter::Ids(vec![super_seed.role_id]);

        let seen = svc.role_options(&root, &by_id).await.unwrap();
        let hidden = svc.role_options(&operator, &by_id).await.unwrap();
        let first = svc
            .role_options(&operator, &OptionFilter::First)
            .await
            .unwrap();

        assert_eq!(labels(&seen), ["System · Super Admin"]);
        assert!(hidden.is_empty());
        assert_eq!(labels(&first), ["Platform · Position of op@example.com"]);
    }

    #[sqlx::test]
    async fn options_give_at_most_20_rows_in_the_same_number_of_statements(pool: PgPool) {
        // D10, T09: the parent path does not add a statement per row.
        let one = one_connection_pool(&pool).await;
        let svc = service(&one);
        let (root, _) = super_actor(&pool, "root@example.com").await;
        seed_role(&pool, "Akademik", "Dekan").await;
        let mut counts = Vec::new();
        for (from, to) in [(0, 1), (1, 2), (2, 25)] {
            for n in from..to {
                seed_role(&pool, "Ujian", &format!("Pengawas {n:02}")).await;
                child(&pool, "Ujian", "Akademik").await;
            }
            let (rows, statements) =
                count_queries(svc.role_options(&root, &search("pengawas"))).await;
            counts.push((rows.unwrap().len(), statements));
        }

        assert_eq!(counts[1].0, 2);
        assert_eq!(counts[2].0, 20);
        assert_eq!(counts[1].1, counts[2].1, "{counts:?}");
    }

    #[sqlx::test]
    async fn the_301st_request_in_a_minute_is_429_and_a_failing_store_is_503(pool: PgPool) {
        // S15
        let svc = service(&pool);
        let (root, _) = super_actor(&pool, "root@example.com").await;
        for _ in 0..OPTIONS_LIMIT {
            svc.count_options_request(&root).await.unwrap();
        }

        let blocked = svc.role_options(&root, &OptionFilter::First).await;
        let broken = service_with_store(&pool, Arc::new(BrokenStore))
            .role_options(&root, &OptionFilter::First)
            .await;

        assert!(matches!(blocked, Err(E::RateLimited { .. })), "{blocked:?}");
        assert!(
            matches!(broken, Err(E::LimitStoreUnavailable)),
            "{broken:?}"
        );
    }
}
