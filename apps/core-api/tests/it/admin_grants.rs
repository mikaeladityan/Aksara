//! S17 for the admin tables: the runtime role `aksara_app` owns no table and holds only the
//! grants of docs/modules/admin-auth/data.md. A table owner bypasses table privileges, so the
//! ownership check matters as much as the grants.

use sqlx::PgPool;

/// (table, table-level privileges, columns with UPDATE).
const TABLES: [(&str, &[&str], &[&str]); 8] = [
    (
        "admin_accounts",
        &["INSERT", "SELECT"],
        &[
            "email",
            "failed_login_count",
            "last_login_at",
            "locked_until",
            "name",
            "password_changed_at",
            "password_hash",
            "password_reset_required",
            "role_id",
            "status",
            "updated_at",
            "version",
        ],
    ),
    // DELETE on the four organization tables: a row that nothing uses can go (ADR 0020).
    (
        "admin_divisions",
        // INSERT on named columns only: never `is_system`.
        &["DELETE", "SELECT"],
        &["name", "parent_id", "status", "updated_at", "version"],
    ),
    // DELETE: an MFA reset removes the credential, a renewal replaces the recovery codes.
    (
        "admin_mfa_credentials",
        &["DELETE", "INSERT", "SELECT"],
        &[
            "confirmed_at",
            "created_at",
            "key_id",
            "last_used_step",
            "secret_encrypted",
        ],
    ),
    (
        "admin_mfa_recovery_codes",
        &["DELETE", "INSERT", "SELECT"],
        &["used_at"],
    ),
    (
        "admin_positions",
        // INSERT on named columns only: never `is_system`.
        &["DELETE", "SELECT"],
        &["is_cross_division", "name", "rank", "updated_at", "version"],
    ),
    // DELETE: a key set change replaces the key rows (admin-accounts BR9).
    (
        "admin_role_permissions",
        &["DELETE", "INSERT", "SELECT"],
        &[],
    ),
    (
        "admin_roles",
        &["DELETE", "INSERT", "SELECT"],
        &["updated_at", "version"],
    ),
    // DELETE only here, for the purge job.
    (
        "admin_sessions",
        &["DELETE", "INSERT", "SELECT"],
        &["last_seen_at", "revoked_at"],
    ),
];

#[sqlx::test]
async fn the_app_role_owns_no_admin_table_and_has_only_the_planned_grants(pool: PgPool) {
    // The role is made once per cluster by the setup (README.md → Local setup → Local setup, CI), never by a test.
    let role_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'aksara_app')")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        role_exists,
        "run `createuser --no-login aksara_app` once (README.md → Local setup)"
    );

    let owners: Vec<(String, String)> = sqlx::query_as(
        "SELECT tablename::text, tableowner::text FROM pg_tables
          WHERE schemaname = 'public' AND tablename LIKE 'admin\\_%' ORDER BY tablename",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        owners
            .iter()
            .map(|(table, _)| table.as_str())
            .collect::<Vec<_>>(),
        TABLES.map(|(table, _, _)| table)
    );
    for (table, owner) in &owners {
        assert_ne!(
            owner, "aksara_app",
            "{table} must not be owned by the runtime role"
        );
    }

    for (table, expected, update_columns) in TABLES {
        let privileges: Vec<(String, bool)> = sqlx::query_as(
            "SELECT p, has_table_privilege('aksara_app', $1, p)
               FROM unnest(ARRAY['DELETE', 'INSERT', 'SELECT', 'TRUNCATE', 'UPDATE']) AS p
              ORDER BY p",
        )
        .bind(table)
        .fetch_all(&pool)
        .await
        .unwrap();
        let granted: Vec<&str> = privileges
            .iter()
            .filter(|(_, has)| *has)
            .map(|(p, _)| p.as_str())
            .collect();
        assert_eq!(granted, expected, "grants on {table}");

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
