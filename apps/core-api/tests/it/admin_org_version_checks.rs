//! D12 and BR17 for the admin org tables: every check holds by direct SQL that skips the service.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use sqlx::PgPool;

const SEED: [&str; 3] = [
    "INSERT INTO admin_divisions (id, name) VALUES (gen_random_uuid(), 'Keuangan')",
    "INSERT INTO admin_positions (id, name, rank) VALUES (gen_random_uuid(), 'Staf', 1)",
    "INSERT INTO admin_roles (id, division_id, position_id)
     SELECT gen_random_uuid(), d.id, p.id FROM admin_divisions d, admin_positions p",
];

/// Table, its version CHECK, and the statements that write it.
const TABLES: [(&str, &str, &str, &str); 3] = [
    (
        "admin_divisions",
        "admin_divisions_version_ck",
        "SELECT version FROM admin_divisions",
        "UPDATE admin_divisions SET version = $1",
    ),
    (
        "admin_positions",
        "admin_positions_version_ck",
        "SELECT version FROM admin_positions",
        "UPDATE admin_positions SET version = $1",
    ),
    (
        "admin_roles",
        "admin_roles_version_ck",
        "SELECT version FROM admin_roles",
        "UPDATE admin_roles SET version = $1",
    ),
];

async fn seed(pool: &PgPool) {
    for sql in SEED {
        sqlx::query(sql).execute(pool).await.unwrap();
    }
}

/// BR17: a row inserted without a `version` starts at 1.
#[sqlx::test]
async fn a_new_division_position_and_role_start_at_version_1(pool: PgPool) {
    seed(&pool).await;

    for (table, _, read, _) in TABLES {
        let version: i32 = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
        assert_eq!(version, 1, "{table}");
    }
}

/// D12: a `version` below 1 is refused by the named CHECK on all three tables.
#[sqlx::test]
async fn version_below_one_is_refused_by_the_check(pool: PgPool) {
    seed(&pool).await;

    for (table, check, read, write) in TABLES {
        for bad in [0_i32, -1] {
            let err = sqlx::query(write)
                .bind(bad)
                .execute(&pool)
                .await
                .unwrap_err();
            let constraint = err
                .as_database_error()
                .and_then(|e| e.constraint().map(str::to_owned));
            assert_eq!(constraint.as_deref(), Some(check), "{table}: {err:?}");
        }
        let version: i32 = sqlx::query_scalar(read).fetch_one(&pool).await.unwrap();
        assert_eq!(version, 1, "{table}");
    }
}
