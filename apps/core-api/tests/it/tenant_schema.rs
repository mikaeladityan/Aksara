//! The Lembaga tables of docs/modules/lembaga/data.md: constraints (D13), the grants of the runtime
//! role (S17), the row level security with the own-row reads of ADR 0022 (D16), and the trigger that
//! keeps one Pemilik (BR6).

// clippy's allow-unwrap-in-tests covers #[test] fns, not these helpers.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed seed or read must abort the test"
)]

use std::{pin::pin, time::Duration};

use platform::db::{begin_account, begin_tenant};
use sqlx::{AssertSqlSafe, PgPool};
use uuid::Uuid;

use crate::common::{runtime_role_pool, tenants::wait_for_blocked_statements};

/// (table, table-level privileges, columns with UPDATE).
type Grants = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

const TABLES: [Grants; 4] = [
    (
        "tenants",
        &["DELETE", "INSERT", "SELECT"],
        &[
            "city_code",
            "closed_at",
            "kind",
            "name",
            "updated_at",
            "version",
        ],
    ),
    (
        "portal_members",
        &["DELETE", "INSERT", "SELECT"],
        &["owner_slot", "roles", "updated_at", "version"],
    ),
    (
        "portal_invitations",
        &["DELETE", "INSERT", "SELECT"],
        &["ended_at", "expires_at", "status", "updated_at"],
    ),
    (
        "portal_invitation_sends",
        &["DELETE", "INSERT", "SELECT"],
        &[],
    ),
];

async fn run(pool: &PgPool, sql: String) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(AssertSqlSafe(sql)).execute(pool).await?;
    Ok(())
}

/// The name of the constraint that refuses `sql`.
async fn constraint_of(pool: &PgPool, sql: String) -> String {
    let error = run(pool, sql).await.unwrap_err();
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

async fn tenant(pool: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO tenants (id, name, kind, city_code) VALUES ($1, 'Bimbel Cerdas', 'course', '35.78')",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
    id
}

fn member_sql(tenant: Uuid, account: Uuid, roles: &str, slot: &str) -> String {
    format!(
        "INSERT INTO portal_members (tenant_id, id, account_id, roles, owner_slot)
         VALUES ('{tenant}', '{}', '{account}', '{roles}', {slot})",
        Uuid::now_v7()
    )
}

fn invitation_sql(tenant: Uuid, inviter: Uuid, email: &str, status: &str, ended: &str) -> String {
    format!(
        "INSERT INTO portal_invitations (tenant_id, id, email, roles, invited_by, status, expires_at, ended_at)
         VALUES ('{tenant}', '{}', '{email}', '{{teacher}}', '{inviter}', '{status}', now() + interval '7 days', {ended})",
        Uuid::now_v7()
    )
}

/// A Lembaga with `owner` as its Pemilik.
async fn owned_tenant(pool: &PgPool, owner: Uuid, slot: i16) -> Uuid {
    let id = tenant(pool).await;
    run(pool, member_sql(id, owner, "{owner}", &slot.to_string()))
        .await
        .unwrap();
    id
}

#[sqlx::test]
async fn the_app_role_has_only_the_planned_grants_on_the_lembaga_tables(pool: PgPool) {
    for (table, expected, update_columns) in TABLES {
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
    for (table, column) in [
        ("portal_sessions", "active_tenant_id"),
        ("portal_accounts", "last_tenant_id"),
    ] {
        let may: bool =
            sqlx::query_scalar("SELECT has_column_privilege('aksara_app', $1, $2, 'UPDATE')")
                .bind(table)
                .bind(column)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(may, "UPDATE on {table}.{column}");
    }
}

#[sqlx::test]
async fn a_lembaga_keeps_a_named_kind_and_city(pool: PgPool) {
    // BR1, D13
    let insert = |name: &str, kind: &str, city: &str| {
        format!(
            "INSERT INTO tenants (id, name, kind, city_code) VALUES ('{}', '{name}', '{kind}', '{city}')",
            Uuid::now_v7()
        )
    };
    for (sql, constraint) in [
        (insert("Ab", "school", "35.78"), "tenants_name_ck"),
        (insert(" Abc", "school", "35.78"), "tenants_name_ck"),
        (
            insert(&"x".repeat(101), "school", "35.78"),
            "tenants_name_ck",
        ),
        (insert("Abc", "shop", "35.78"), "tenants_kind_ck"),
        (insert("Abc", "school", "3578"), "tenants_city_code_ck"),
    ] {
        assert_eq!(constraint_of(&pool, sql.clone()).await, constraint, "{sql}");
    }
}

#[sqlx::test]
async fn a_member_holds_known_roles_once_and_a_seat_as_pemilik(pool: PgPool) {
    // BR2, BR4, D13
    let budi = account(&pool, "budi@example.test").await;
    let sari = account(&pool, "sari@example.test").await;
    let first = owned_tenant(&pool, budi, 1).await;
    let second = tenant(&pool).await;

    for (sql, constraint) in [
        (
            member_sql(first, sari, "{}", "NULL"),
            "portal_members_roles_ck",
        ),
        (
            member_sql(first, sari, "{boss}", "NULL"),
            "portal_members_roles_ck",
        ),
        (
            member_sql(first, sari, "{teacher,teacher}", "NULL"),
            "portal_members_roles_ck",
        ),
        (
            member_sql(first, sari, "{owner}", "NULL"),
            "portal_members_owner_slot_ck",
        ),
        (
            member_sql(first, sari, "{teacher}", "2"),
            "portal_members_owner_slot_ck",
        ),
        (
            member_sql(first, sari, "{owner}", "4"),
            "portal_members_owner_slot_ck",
        ),
        (
            member_sql(first, budi, "{teacher}", "NULL"),
            "portal_members_account_uq",
        ),
        (
            member_sql(second, budi, "{owner}", "1"),
            "portal_members_seat_uq",
        ),
    ] {
        assert_eq!(constraint_of(&pool, sql.clone()).await, constraint, "{sql}");
    }
}

#[sqlx::test]
async fn an_email_has_one_open_invitation_and_an_end_only_when_it_is_over(pool: PgPool) {
    // BR9, BR12, D13
    let budi = account(&pool, "budi@example.test").await;
    let id = owned_tenant(&pool, budi, 1).await;
    run(
        &pool,
        invitation_sql(id, budi, "a@example.test", "open", "NULL"),
    )
    .await
    .unwrap();
    run(
        &pool,
        invitation_sql(id, budi, "a@example.test", "declined", "now()"),
    )
    .await
    .unwrap();

    for (sql, constraint) in [
        (
            invitation_sql(id, budi, "a@example.test", "open", "NULL"),
            "portal_invitations_open_email_uq",
        ),
        (
            invitation_sql(id, budi, "A@example.test", "open", "NULL"),
            "portal_invitations_email_ck",
        ),
        (
            invitation_sql(id, budi, "b@example.test", "lost", "now()"),
            "portal_invitations_status_ck",
        ),
        (
            invitation_sql(id, budi, "b@example.test", "open", "now()"),
            "portal_invitations_ended_ck",
        ),
        (
            invitation_sql(id, budi, "b@example.test", "expired", "NULL"),
            "portal_invitations_ended_ck",
        ),
    ] {
        assert_eq!(constraint_of(&pool, sql.clone()).await, constraint, "{sql}");
    }
}

#[sqlx::test]
async fn the_new_mail_kind_is_known(pool: PgPool) {
    run(
        &pool,
        "INSERT INTO portal_mail_requests (kind, email_hash, sent_count)
         VALUES ('invitation', decode(repeat('ab', 32), 'hex'), 1)"
            .to_owned(),
    )
    .await
    .unwrap();
}

#[sqlx::test]
async fn a_lembaga_never_stays_without_a_pemilik(pool: PgPool) {
    // BR6: the trigger is deferred, so a swap of the Pemilik in one transaction passes.
    let budi = account(&pool, "budi@example.test").await;
    let sari = account(&pool, "sari@example.test").await;
    let id = owned_tenant(&pool, budi, 1).await;
    run(&pool, member_sql(id, sari, "{teacher}", "NULL"))
        .await
        .unwrap();

    for sql in [
        format!("DELETE FROM portal_members WHERE account_id = '{budi}'"),
        format!(
            "UPDATE portal_members SET roles = '{{teacher}}', owner_slot = NULL WHERE account_id = '{budi}'"
        ),
    ] {
        assert_eq!(
            constraint_of(&pool, sql.clone()).await,
            "portal_members_last_owner_ck",
            "{sql}"
        );
    }

    run(
        &pool,
        format!(
            "BEGIN;
             UPDATE portal_members SET roles = '{{teacher}}', owner_slot = NULL WHERE account_id = '{budi}';
             UPDATE portal_members SET roles = '{{owner}}', owner_slot = 1 WHERE account_id = '{sari}';
             COMMIT;"
        ),
    )
    .await
    .unwrap();
    // The deletion of a whole Lembaga removes the members and the `tenants` row together.
    run(
        &pool,
        format!(
            "BEGIN; DELETE FROM portal_members; DELETE FROM tenants WHERE id = '{id}'; COMMIT;"
        ),
    )
    .await
    .unwrap();
}

#[sqlx::test]
async fn two_commits_that_each_remove_a_pemilik_never_both_pass(pool: PgPool) {
    // BR6, D13. A second deferred trigger holds the first commit after its owner check.
    let budi = account(&pool, "budi@example.test").await;
    let sari = account(&pool, "sari@example.test").await;
    let id = owned_tenant(&pool, budi, 1).await;
    run(&pool, member_sql(id, sari, "{owner}", "1"))
        .await
        .unwrap();
    run(
        &pool,
        format!(
            "CREATE FUNCTION hold_commit() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
                 IF OLD.account_id = '{budi}' THEN PERFORM pg_advisory_xact_lock(4713); END IF;
                 RETURN NULL;
             END $$;
             CREATE CONSTRAINT TRIGGER zz_hold_commit AFTER DELETE ON portal_members
                 DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION hold_commit();"
        ),
    )
    .await
    .unwrap();
    let mut holder = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(4713)")
        .execute(&mut *holder)
        .await
        .unwrap();
    let mut first = pool.begin().await.unwrap();
    let mut second = pool.begin().await.unwrap();
    for (tx, account) in [(&mut first, budi), (&mut second, sari)] {
        sqlx::query("DELETE FROM portal_members WHERE account_id = $1")
            .bind(account)
            .execute(&mut **tx)
            .await
            .unwrap();
    }
    let second_commit = async {
        wait_for_blocked_statements(&pool, 1).await;
        let mut commit = pin!(second.commit());
        // Either the second commit ends while the first is held, or it waits for the first.
        let early = tokio::select! {
            result = &mut commit => Some(result),
            () = wait_for_blocked_statements(&pool, 2) => None,
        };
        holder.commit().await.unwrap();
        match early {
            Some(result) => result,
            None => commit.await,
        }
    };

    let (first, second) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(first.commit(), second_commit)
    })
    .await
    .unwrap();

    let failed: Vec<sqlx::Error> = [first, second]
        .into_iter()
        .filter_map(Result::err)
        .collect();
    assert_eq!(failed.len(), 1, "exactly one commit succeeds: {failed:?}");
    assert_eq!(
        failed[0]
            .as_database_error()
            .and_then(sqlx::error::DatabaseError::constraint),
        Some("portal_members_last_owner_ck")
    );
}

#[sqlx::test]
async fn a_runtime_commit_runs_the_trigger_inside_its_tenant(pool: PgPool) {
    // The deferred check reads under the policy of the transaction that wrote.
    let budi = account(&pool, "budi@example.test").await;
    let id = owned_tenant(&pool, budi, 1).await;
    let runtime = runtime_role_pool(&pool);

    let mut tx = begin_tenant(&runtime, id).await.unwrap();
    sqlx::query("DELETE FROM portal_members")
        .execute(&mut *tx)
        .await
        .unwrap();
    let error = tx.commit().await.unwrap_err();

    assert_eq!(
        error
            .as_database_error()
            .and_then(sqlx::error::DatabaseError::constraint),
        Some("portal_members_last_owner_ck")
    );
}

#[sqlx::test]
async fn the_account_policy_shows_own_rows_only(pool: PgPool) {
    // AB14, ADR 0022: no filter in the query, so only the policy protects the rows.
    let budi = account(&pool, "budi@example.test").await;
    let sari = account(&pool, "sari@example.test").await;
    let first = owned_tenant(&pool, budi, 1).await;
    let second = owned_tenant(&pool, sari, 1).await;
    for (tenant, inviter, email) in [
        (first, budi, "sari@example.test"),
        (second, sari, "other@example.test"),
    ] {
        run(
            &pool,
            invitation_sql(tenant, inviter, email, "open", "NULL"),
        )
        .await
        .unwrap();
    }
    let runtime = runtime_role_pool(&pool);

    let mut tx = begin_account(&runtime, sari, "sari@example.test")
        .await
        .unwrap();
    let members: Vec<Uuid> = sqlx::query_scalar("SELECT account_id FROM portal_members")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    let invitations: Vec<String> = sqlx::query_scalar("SELECT email FROM portal_invitations")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    let changed = sqlx::query("UPDATE portal_members SET version = version + 1")
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    let deleted = sqlx::query("DELETE FROM portal_invitations")
        .execute(&mut *tx)
        .await
        .unwrap()
        .rows_affected();
    tx.commit().await.unwrap();

    assert_eq!(members, [sari]);
    assert_eq!(invitations, ["sari@example.test"]);
    assert_eq!((changed, deleted), (0, 0), "the account path never writes");
}

#[sqlx::test]
async fn the_tenant_policy_shows_one_lembaga(pool: PgPool) {
    let budi = account(&pool, "budi@example.test").await;
    let sari = account(&pool, "sari@example.test").await;
    let first = owned_tenant(&pool, budi, 1).await;
    owned_tenant(&pool, sari, 1).await;
    let runtime = runtime_role_pool(&pool);

    let mut tx = begin_tenant(&runtime, first).await.unwrap();
    let members: Vec<Uuid> = sqlx::query_scalar("SELECT account_id FROM portal_members")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let outside: i64 = sqlx::query_scalar("SELECT count(*) FROM portal_members")
        .fetch_one(&runtime)
        .await
        .unwrap();

    assert_eq!(members, [budi]);
    assert_eq!(outside, 0, "no Tenant and no account: no row");
}

#[sqlx::test]
async fn a_deleted_lembaga_leaves_no_session_or_account_pointing_at_it(pool: PgPool) {
    let budi = account(&pool, "budi@example.test").await;
    let id = tenant(&pool).await;
    run(
        &pool,
        format!(
            "INSERT INTO portal_sessions (id, account_id, expires_at, active_tenant_id)
             VALUES ('{}', '{budi}', now() + interval '1 day', '{id}');
             UPDATE portal_accounts SET last_tenant_id = '{id}';
             DELETE FROM tenants WHERE id = '{id}'",
            Uuid::now_v7()
        ),
    )
    .await
    .unwrap();

    let left: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(active_tenant_id) FROM portal_sessions)
              + (SELECT count(last_tenant_id) FROM portal_accounts)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(left, 0);
}
