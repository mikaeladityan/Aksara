//! The Portal tables of docs/modules/portal-auth/data.md: constraints (D13) and the grants of the
//! runtime role (S17).

// clippy's allow-unwrap-in-tests covers #[test] fns, not these helpers.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

/// (table, table-level privileges, columns with UPDATE).
type Grants = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

const TABLES: [Grants; 7] = [
    (
        "portal_accounts",
        &["INSERT", "SELECT"],
        &[
            "failed_login_count",
            "last_login_at",
            "last_tenant_id",
            "locked_until",
            "password_changed_at",
            "password_hash",
            "updated_at",
        ],
    ),
    ("portal_identities", &["INSERT", "SELECT"], &[]),
    (
        "portal_registrations",
        &["DELETE", "INSERT", "SELECT"],
        &["expires_at", "id", "name", "requested_at"],
    ),
    (
        "portal_password_resets",
        &["DELETE", "INSERT", "SELECT"],
        &["expires_at", "id", "requested_at"],
    ),
    (
        "portal_mail_requests",
        &["DELETE", "INSERT", "SELECT"],
        &["last_sent_at", "sent_count", "window_started_at"],
    ),
    ("mail_deliveries", &["DELETE", "INSERT", "SELECT"], &[]),
    (
        "portal_sessions",
        &["DELETE", "INSERT", "SELECT"],
        &["active_tenant_id", "last_seen_at", "revoked_at"],
    ),
];

const HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$YxeDzyLedl4/Er4EX9JPUQ$0Tkcf2j7OksHehdhyWfg1IyD3Uaz+IDzdHhhtgZqPaM";

#[sqlx::test]
async fn the_app_role_has_only_the_planned_grants_on_the_portal_tables(pool: PgPool) {
    for (table, expected, update_columns) in TABLES {
        let owner: String =
            sqlx::query_scalar("SELECT tableowner::text FROM pg_tables WHERE tablename = $1")
                .bind(table)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_ne!(owner, "aksara_app", "{table} has the wrong owner");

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

/// The name of the constraint that refuses `sql`.
async fn constraint_of(pool: &PgPool, sql: &str) -> String {
    let error = sqlx::raw_sql(AssertSqlSafe(sql.to_owned()))
        .execute(pool)
        .await
        .unwrap_err();
    let sqlx::Error::Database(db) = &error else {
        return error.to_string();
    };
    db.constraint()
        .map_or_else(|| error.to_string(), str::to_owned)
}

async fn account(pool: &PgPool, email: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO portal_accounts (id, email, name) VALUES ($1, $2, 'Budi')")
        .bind(id)
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    id
}

#[sqlx::test]
async fn an_account_keeps_one_lower_case_email_and_a_whole_password(pool: PgPool) {
    // BR1, D13
    account(&pool, "budi@example.test").await;
    let insert = |email: &str, name: &str, password: &str| {
        format!(
            "INSERT INTO portal_accounts (id, email, name, password_hash, password_changed_at)
             VALUES ('{}', '{email}', '{name}', {password})",
            Uuid::now_v7()
        )
    };
    let none = "NULL, NULL";

    for (sql, constraint) in [
        (
            insert("budi@example.test", "B", none),
            "portal_accounts_email_uq",
        ),
        (
            insert("BUDI2@example.test", "B", none),
            "portal_accounts_email_ck",
        ),
        (
            insert("a@example.test", " B", none),
            "portal_accounts_name_ck",
        ),
        (
            insert("a@example.test", "", none),
            "portal_accounts_name_ck",
        ),
        (
            insert("a@example.test", "B", "'plain', now()"),
            "portal_accounts_password_hash_ck",
        ),
        (
            insert("a@example.test", "B", &format!("'{HASH}', NULL")),
            "portal_accounts_password_pair_ck",
        ),
        (
            insert("a@example.test", "B", "NULL, now()"),
            "portal_accounts_password_pair_ck",
        ),
        (
            "UPDATE portal_accounts SET failed_login_count = -1".to_owned(),
            "portal_accounts_failed_login_count_ck",
        ),
    ] {
        assert_eq!(constraint_of(&pool, &sql).await, constraint, "{sql}");
    }
}

#[sqlx::test]
async fn an_account_has_at_most_one_google_identity_and_a_sub_has_one_account(pool: PgPool) {
    // BR16, BR25, AB8
    let budi = account(&pool, "budi@example.test").await;
    let sari = account(&pool, "sari@example.test").await;
    let insert = |provider: &str, subject: &str, account: Uuid| {
        format!(
            "INSERT INTO portal_identities (provider, subject, account_id)
             VALUES ('{provider}', '{subject}', '{account}')"
        )
    };
    sqlx::raw_sql(AssertSqlSafe(insert("google", "sub-1", budi)))
        .execute(&pool)
        .await
        .unwrap();

    for (sql, constraint) in [
        (insert("google", "sub-1", sari), "portal_identities_pk"),
        (
            insert("google", "sub-2", budi),
            "portal_identities_account_provider_uq",
        ),
        (
            insert("github", "sub-3", sari),
            "portal_identities_provider_ck",
        ),
        (insert("google", "", sari), "portal_identities_subject_ck"),
        (
            insert("google", &"x".repeat(256), sari),
            "portal_identities_subject_ck",
        ),
        (
            insert("google", "sub-4", Uuid::now_v7()),
            "portal_identities_account_fk",
        ),
    ] {
        assert_eq!(constraint_of(&pool, &sql).await, constraint, "{sql}");
    }
}

#[sqlx::test]
async fn open_requests_and_counters_keep_their_keys_and_ranges(pool: PgPool) {
    // BR4, BR12, BR21, D13
    let budi = account(&pool, "budi@example.test").await;
    let registration = |email: &str, expires: &str| {
        format!(
            "INSERT INTO portal_registrations (id, email, name, expires_at)
             VALUES ('{}', '{email}', 'B', {expires})",
            Uuid::now_v7()
        )
    };
    let reset = |expires: &str| {
        format!(
            "INSERT INTO portal_password_resets (account_id, id, expires_at)
             VALUES ('{budi}', '{}', {expires})",
            Uuid::now_v7()
        )
    };
    let mail_request = |kind: &str, hash_bytes: usize, count: i16| {
        format!(
            "INSERT INTO portal_mail_requests (kind, email_hash, sent_count)
             VALUES ('{kind}', decode(repeat('ab', {hash_bytes}), 'hex'), {count})"
        )
    };
    let later = "now() + interval '1 hour'";
    for sql in [
        registration("new@example.test", later),
        reset(later),
        mail_request("registration", 32, 1),
    ] {
        sqlx::raw_sql(AssertSqlSafe(sql))
            .execute(&pool)
            .await
            .unwrap();
    }

    for (sql, constraint) in [
        (
            registration("new@example.test", later),
            "portal_registrations_email_uq",
        ),
        (
            registration("NEW2@example.test", later),
            "portal_registrations_email_ck",
        ),
        (
            registration("a@example.test", "now()"),
            "portal_registrations_expires_ck",
        ),
        (reset(later), "portal_password_resets_pk"),
        (
            "UPDATE portal_password_resets SET expires_at = requested_at".to_owned(),
            "portal_password_resets_expires_ck",
        ),
        (
            mail_request("registration", 32, 1),
            "portal_mail_requests_pk",
        ),
        (mail_request("other", 32, 1), "portal_mail_requests_kind_ck"),
        (
            mail_request("password_reset", 31, 1),
            "portal_mail_requests_email_hash_ck",
        ),
        (
            mail_request("password_reset", 32, 0),
            "portal_mail_requests_sent_count_ck",
        ),
    ] {
        assert_eq!(constraint_of(&pool, &sql).await, constraint, "{sql}");
    }
}

#[sqlx::test]
async fn a_mail_id_is_claimed_once_and_a_session_keeps_its_times(pool: PgPool) {
    // J03, BR9
    let budi = account(&pool, "budi@example.test").await;
    let claim = format!(
        "INSERT INTO mail_deliveries (mail_id) VALUES ('{}')",
        Uuid::now_v7()
    );
    sqlx::raw_sql(AssertSqlSafe(claim.clone()))
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(constraint_of(&pool, &claim).await, "mail_deliveries_pk");

    let session = |expires: &str, agent: &str| {
        format!(
            "INSERT INTO portal_sessions (id, account_id, expires_at, user_agent)
             VALUES ('{}', '{budi}', {expires}, '{agent}')",
            Uuid::now_v7()
        )
    };
    for (sql, constraint) in [
        (session("now()", "a"), "portal_sessions_expires_ck"),
        (
            session("now() + interval '1 day'", &"x".repeat(501)),
            "portal_sessions_user_agent_ck",
        ),
    ] {
        assert_eq!(constraint_of(&pool, &sql).await, constraint, "{sql}");
    }
}
