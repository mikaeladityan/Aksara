//! Fixtures for the admin accounts service tests. Test only.

use std::sync::Arc;

use sqlx::PgPool;

use super::AdminAccountsService;
use crate::{
    modules::admin::auth::test_support::{Seed, seed_account},
    permission::{Actor, Permission},
};
use platform::{
    pagination::plan_nodes,
    rate_limit::{RateLimitStore, fakes::FakeStore},
};

pub(crate) fn service(pool: &PgPool) -> AdminAccountsService {
    AdminAccountsService::new(pool.clone(), Arc::new(FakeStore::default()))
}

pub(crate) fn service_with_store(
    pool: &PgPool,
    store: Arc<dyn RateLimitStore>,
) -> AdminAccountsService {
    AdminAccountsService::new(pool.clone(), store)
}

/// An active Super Admin Account (system Role, settled password) and its `Actor`.
pub(crate) async fn super_actor(pool: &PgPool, email: &str) -> (Actor, Seed) {
    let seed = seed_account(pool, email, &[], true).await;
    let actor = Actor::new(seed.account_id, Permission::ADMIN.iter().copied(), false);
    (actor, seed)
}

/// An active Account on a normal Role, holding only `keys`.
pub(crate) async fn limited_actor(
    pool: &PgPool,
    email: &str,
    keys: &[Permission],
) -> (Actor, Seed) {
    let raw: Vec<&str> = keys.iter().map(|key| key.key()).collect();
    let seed = seed_account(pool, email, &raw, false).await;
    let actor = Actor::new(seed.account_id, keys.iter().copied(), false);
    (actor, seed)
}

pub(crate) async fn audit_count(pool: &PgPool, action: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM audit_logs WHERE action = $1")
        .bind(action)
        .fetch_one(pool)
        .await
        .unwrap()
}

pub(crate) async fn audit_payload(pool: &PgPool, action: &str) -> serde_json::Value {
    sqlx::query_scalar(
        "SELECT payload FROM audit_logs WHERE action = $1 ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(action)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Each index must appear in the plan of `sql`, and no `Seq Scan` may appear (AC4b, N3).
pub(crate) async fn assert_plan(pool: &PgPool, label: &str, sql: &str, indexes: &[&str]) {
    let nodes = plan_nodes(pool, sql).await;
    for index in indexes {
        assert!(
            nodes
                .iter()
                .any(|(_, name)| name.as_deref() == Some(*index)),
            "{label} misses {index}: {nodes:?}"
        );
    }
    assert!(
        nodes.iter().all(|(kind, _)| kind != "Seq Scan"),
        "{label}: {nodes:?}"
    );
}
