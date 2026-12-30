//! S17 for the platform tables and for every table: the runtime role `aksara_app` can read each
//! table it uses. `outbox_jobs` and `idempotency_keys` hold only the grants their code needs.

// clippy's allow-unwrap-in-tests covers #[test] fns, not this helper.
#![expect(
    clippy::unwrap_used,
    reason = "test helper: a failed query must abort the test"
)]

use sqlx::PgPool;

/// (table, table-level privileges, columns with UPDATE).
const TABLES: [(&str, &[&str], &[&str]); 3] = [
    // Append-only (S17): no UPDATE and no DELETE for the runtime role.
    ("audit_logs", &["INSERT", "SELECT"], &[]),
    // The relay moves `run_after`, marks `sent_at`, counts failures; the schedule purges sent rows.
    (
        "outbox_jobs",
        &["DELETE", "INSERT", "SELECT"],
        &["attempts", "last_error", "run_after", "sent_at"],
    ),
    // The claim completes a row; the 24 h retention and a failed claim delete rows (S11).
    (
        "idempotency_keys",
        &["DELETE", "INSERT", "SELECT"],
        &["response_body", "response_status", "status", "updated_at"],
    ),
];

async fn assert_role_exists(pool: &PgPool) {
    let role_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app')")
            .fetch_one(pool)
            .await
            .unwrap();
    assert!(
        role_exists,
        "run `createuser --no-login aksara_app` once (README.md → Local setup)"
    );
}

#[sqlx::test]
async fn the_app_role_has_only_the_planned_grants_on_the_platform_tables(pool: PgPool) {
    assert_role_exists(&pool).await;
    for (table, expected, update_columns) in TABLES {
        let owner: String =
            sqlx::query_scalar("SELECT tableowner::text FROM pg_tables WHERE tablename = $1")
                .bind(table)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_ne!(
            owner, "aksara_app",
            "{table} must not be owned by the runtime role"
        );

        let granted: Vec<String> = sqlx::query_scalar(
            "SELECT p FROM unnest(ARRAY['DELETE', 'INSERT', 'SELECT', 'TRUNCATE', 'UPDATE']) AS p
              WHERE has_table_privilege('aksara_app', $1, p) ORDER BY p",
        )
        .bind(table)
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(granted, expected, "table grants on {table}");

        let updatable: Vec<String> = sqlx::query_scalar(
            "SELECT attname::text FROM pg_attribute
              WHERE attrelid = $1::regclass AND attnum > 0 AND NOT attisdropped
                AND has_column_privilege('aksara_app', $1, attname::text, 'UPDATE')
              ORDER BY attname",
        )
        .bind(table)
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(updatable, update_columns, "UPDATE columns on {table}");
    }
}

/// A new table without a grant fails here, not on a server (staging, 2026-11-29).
#[sqlx::test]
async fn the_app_role_can_read_every_table(pool: PgPool) {
    assert_role_exists(&pool).await;
    let unreadable: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
          WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') AND c.relname <> '_sqlx_migrations'
            AND NOT has_table_privilege('aksara_app', c.oid, 'SELECT')
          ORDER BY c.relname",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(
        unreadable.is_empty(),
        "the runtime role cannot read: {unreadable:?}"
    );
}
