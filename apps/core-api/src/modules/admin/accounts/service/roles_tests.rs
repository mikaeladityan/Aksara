//! Statement counts of the Role detail and of the key set save (T09).

use sqlx::PgPool;
use uuid::Uuid;

use super::test_support::{service, super_actor};
use crate::modules::admin::auth::test_support::{seed_account, seed_role};
use platform::test_support::{count_queries, one_connection_pool};

const WHY: &str = "needed for the audit";

fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|k| (*k).to_owned()).collect()
}

/// Keys and Accounts on the Role, up to 20 of each.
async fn fill(pool: &PgPool, role: Uuid, from: u32, to: u32) {
    for n in from..to {
        sqlx::query("INSERT INTO admin_role_permissions (role_id, permission_key) VALUES ($1, $2)")
            .bind(role)
            .bind(format!("legacy:k{n}"))
            .execute(pool)
            .await
            .unwrap();
        let seed = seed_account(pool, &format!("member{n}@example.com"), &[], false).await;
        sqlx::query("UPDATE admin_accounts SET role_id = $2 WHERE id = $1")
            .bind(seed.account_id)
            .bind(role)
            .execute(pool)
            .await
            .unwrap();
    }
}

#[sqlx::test]
async fn a_role_detail_runs_the_same_statements_for_1_and_20_keys_and_accounts(pool: PgPool) {
    // T09, D09. One warmed connection: a cold one adds enum type lookups.
    let one = one_connection_pool(&pool).await;
    let svc = service(&one);
    super_actor(&pool, "root@example.com").await; // BR6 refuses a move without a Super Admin
    let role = seed_role(&pool, "Exam", "Proctor").await;
    fill(&pool, role, 0, 1).await;
    svc.role(role).await.unwrap(); // warm up

    let (first, few) = count_queries(svc.role(role)).await;
    fill(&pool, role, 1, 20).await;
    let (second, many) = count_queries(svc.role(role)).await;

    let (first, second) = (first.unwrap(), second.unwrap());
    assert_eq!((first.row.account_count, second.row.account_count), (1, 20));
    assert_eq!((first.keys.len(), second.keys.len()), (1, 20));
    assert_eq!(few, many);
}

#[sqlx::test]
async fn a_key_set_save_runs_the_same_statements_for_1_and_20_stored_keys(pool: PgPool) {
    // T09, D09.
    let one = one_connection_pool(&pool).await;
    let seeding = service(&pool);
    let svc = service(&one);
    let (actor, _) = super_actor(&pool, "root@example.com").await;
    let role = seed_role(&pool, "Exam", "Proctor").await;
    seeding
        .set_role_permissions(&actor, (role, 1), &keys(&["admin_org:read"]), WHY)
        .await
        .unwrap();
    svc.set_role_permissions(&actor, (role, 2), &keys(&["admin_accounts:read"]), WHY)
        .await
        .unwrap(); // warm up

    let (first, few) =
        count_queries(svc.set_role_permissions(&actor, (role, 3), &keys(&["admin_org:read"]), WHY))
            .await;
    sqlx::query(
        "INSERT INTO admin_role_permissions (role_id, permission_key)
         SELECT $1, 'legacy:k' || g FROM generate_series(1, 19) g",
    )
    .bind(role)
    .execute(&pool)
    .await
    .unwrap();
    let (second, many) = count_queries(svc.set_role_permissions(
        &actor,
        (role, 4),
        &keys(&["admin_accounts:read"]),
        WHY,
    ))
    .await;

    assert_eq!(
        (first.unwrap().row.version, second.unwrap().row.version),
        (4, 5)
    );
    assert_eq!(few, many);
}
