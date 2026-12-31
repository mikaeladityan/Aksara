use std::{str::FromStr, time::Duration};

use anyhow::Context;
use secrecy::{ExposeSecret, SecretString};
use sqlx::{
    PgPool, Postgres, Transaction,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use uuid::Uuid;

use crate::error::AppError;

/// A request waits at most this long for a free connection, then gets 503 (S22). Shorter than the
/// 30 s request timeout, so a full pool fails fast instead of holding the request.
pub const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

/// Postgres cancels a statement that runs longer than this (S22). A job that needs longer sets
/// `SET LOCAL statement_timeout` inside its own transaction.
pub const STATEMENT_TIMEOUT: Duration = Duration::from_secs(10);

/// `statement_timeout` of one list read (ADR 0011, BR5). Shorter than `STATEMENT_TIMEOUT`: a slow
/// list search ends in 504 `timeout` before it holds its connection for long.
pub const LIST_STATEMENT_TIMEOUT: Duration = Duration::from_secs(5);

/// Postgres ends a session that holds an open transaction idle for this long, so a stuck handler
/// cannot keep its row locks (S22, D14).
pub const IDLE_IN_TRANSACTION_TIMEOUT: Duration = Duration::from_secs(15);

/// Pool settings for the API and the worker. `migrate` keeps its own pool without the session
/// timeouts: a migration may run longer than one request.
pub fn pool_options(max_connections: u32) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(ACQUIRE_TIMEOUT)
}

/// The role of the API and the worker (S17). It owns nothing, so the policies of the Tenant tables apply to it.
pub const RUNTIME_ROLE: &str = "aksara_app";

/// Adds the runtime role and the session timeouts as startup parameters, so they hold for every
/// connection, local and deployed. `RESET ROLE` returns to this role, not to the login role.
pub fn runtime_options(options: PgConnectOptions, statement_timeout: Duration) -> PgConnectOptions {
    options.options([("role", RUNTIME_ROLE)]).options([
        ("statement_timeout", statement_timeout.as_millis()),
        (
            "idle_in_transaction_session_timeout",
            IDLE_IN_TRANSACTION_TIMEOUT.as_millis(),
        ),
    ])
}

/// The pool of the API and the worker: connects, then checks the role.
pub async fn connect_runtime(url: &SecretString, max_connections: u32) -> anyhow::Result<PgPool> {
    let options = PgConnectOptions::from_str(url.expose_secret())
        .context("DATABASE_URL is not a Postgres URL")?;
    let pool = pool_options(max_connections)
        .connect_with(runtime_options(options, STATEMENT_TIMEOUT))
        .await
        .context("connect to Postgres (the role aksara_app must exist: AGENTS.md → Local setup)")?;
    // A developer machine may log in as a superuser. A release build may not.
    ensure_runtime_role(&pool, !cfg!(debug_assertions)).await?;
    Ok(pool)
}

/// True when the login role $1 can become a role that escapes the policies: a superuser, `BYPASSRLS`, or the owner of a
/// table. Membership counts, because `SET ROLE` needs no more.
const LOGIN_ESCAPES: &str = "SELECT EXISTS (
    SELECT 1 FROM pg_roles r
     WHERE pg_has_role($1::name, r.oid, 'MEMBER')
       AND (r.rolsuper OR r.rolbypassrls
            OR EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                        WHERE n.nspname = 'public' AND c.relowner = r.oid)))";

/// Row level security does not apply to a superuser, to `BYPASSRLS`, and to a table owner without `FORCE`
/// (ADR 0019). Such a role turns the second protection of the Tenant data off without a sign, so the process stops.
/// `strict_login` also refuses a login role that could switch to such a role.
async fn ensure_runtime_role(pool: &PgPool, strict_login: bool) -> anyhow::Result<()> {
    let role = sqlx::query!(
        r#"SELECT current_user::text AS "name!",
                  (r.rolsuper OR r.rolbypassrls) AS "bypasses!",
                  EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                           WHERE n.nspname = 'public' AND c.relowner = r.oid) AS "owns!",
                  session_user::text AS "login!"
             FROM pg_roles r
            WHERE r.rolname = current_user"#
    )
    .fetch_one(pool)
    .await?;
    let login_escapes: bool = sqlx::query_scalar(LOGIN_ESCAPES)
        .bind(&role.login)
        .fetch_one(pool)
        .await?;
    anyhow::ensure!(
        !role.bypasses && !role.owns,
        "the database role {} bypasses row level security or owns tables; use {RUNTIME_ROLE}",
        role.name
    );
    if login_escapes {
        anyhow::ensure!(
            !strict_login,
            "DATABASE_URL logs in as a role that can become a superuser or the table owner; \
             log in as {RUNTIME_ROLE} or a plain member of it"
        );
        tracing::warn!(
            "DATABASE_URL logs in as a privileged role: allowed on a developer machine only"
        );
    }
    Ok(())
}

/// Starts a transaction for the data of one Tenant (S09, D16). Every query on a Tenant-owned table runs in it.
/// Without it, the policies hide every row. The setting ends with the transaction.
pub async fn begin_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
) -> sqlx::Result<Transaction<'static, Postgres>> {
    let mut tx = pool.begin().await?;
    sqlx::query!(
        r#"SELECT set_config('app.tenant_id', $1, true) AS "tenant!""#,
        tenant_id.to_string(),
    )
    .fetch_one(&mut *tx)
    .await?;
    Ok(tx)
}

/// Starts a transaction for the own rows of one account across Tenants (ADR 0022). Both values come from
/// the session, never from the request. No Tenant is set.
pub async fn begin_account(
    pool: &PgPool,
    account_id: Uuid,
    email: &str,
) -> sqlx::Result<Transaction<'static, Postgres>> {
    let mut tx = pool.begin().await?;
    sqlx::query!(
        r#"SELECT set_config('app.account_id', $1, true) AS "account!",
                  set_config('app.account_email', $2, true) AS "email!""#,
        account_id.to_string(),
        email,
    )
    .fetch_one(&mut *tx)
    .await?;
    Ok(tx)
}

/// Starts the read of one list request (ADR 0011): a read-only `REPEATABLE READ` snapshot, a
/// `LIST_STATEMENT_TIMEOUT`, and a custom plan for each statement (BR2). The settings are local to
/// the transaction, so no pooled connection keeps them. Read through `&mut *tx`, then commit.
pub async fn begin_list_read(pool: &PgPool) -> sqlx::Result<Transaction<'static, Postgres>> {
    let mut tx = pool
        .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .await?;
    sqlx::query!(
        r#"SELECT set_config('statement_timeout', $1, true) AS "timeout!",
                  set_config('plan_cache_mode', 'force_custom_plan', true) AS "plan_cache!""#,
        LIST_STATEMENT_TIMEOUT.as_millis().to_string(),
    )
    .fetch_one(&mut *tx)
    .await?;
    Ok(tx)
}

/// SQLSTATE `query_canceled`: `statement_timeout` expired.
const QUERY_CANCELED: &str = "57014";

/// The `AppError` for a database error a module does not map itself. Use it in the `Db` arm of a
/// module error instead of `AppError::Internal` (E02: there is no `From<sqlx::Error>`).
/// - full or closed pool → 503: the request can be retried;
/// - statement over `STATEMENT_TIMEOUT` → 504, like the request timeout;
/// - anything else → 500, logged once at the boundary (E04).
pub fn app_error(err: sqlx::Error) -> AppError {
    match &err {
        sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => AppError::ServiceUnavailable,
        sqlx::Error::Database(db) if db.code().as_deref() == Some(QUERY_CANCELED) => {
            AppError::Timeout
        }
        _ => AppError::Internal(err.into()),
    }
}

/// True when the error is a UNIQUE violation (SQLSTATE 23505).
pub fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.is_unique_violation())
}

/// True when the error is a FOREIGN KEY violation (SQLSTATE 23503).
pub fn is_foreign_key_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.is_foreign_key_violation())
}

/// True when the error is a CHECK violation (SQLSTATE 23514).
pub fn is_check_violation(err: &sqlx::Error) -> bool {
    matches!(err, sqlx::Error::Database(db) if db.is_check_violation())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::{http::StatusCode, response::IntoResponse};
    use sqlx::{PgPool, postgres::PgPoolOptions};

    use super::{
        ACQUIRE_TIMEOUT, IDLE_IN_TRANSACTION_TIMEOUT, STATEMENT_TIMEOUT, app_error,
        begin_list_read, pool_options, runtime_options,
    };
    use crate::test_support::count_queries;

    /// One connection with the session timeouts of the API (S22), so the session defaults are real.
    async fn one_connection_pool(pool: &PgPool) -> PgPool {
        let options = runtime_options(pool.connect_options().as_ref().clone(), STATEMENT_TIMEOUT);
        PgPoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap()
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_list_read_runs_read_only_with_the_list_settings_and_no_leak(pool: PgPool) {
        // AC5, BR2, BR5: the snapshot and the settings hold inside the transaction only.
        let timed = one_connection_pool(&pool).await;

        let mut tx = begin_list_read(&timed).await.unwrap();
        let timeout: String = sqlx::query_scalar("SHOW statement_timeout")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        let plan_cache: String = sqlx::query_scalar("SHOW plan_cache_mode")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        let isolation: String = sqlx::query_scalar("SHOW transaction_isolation")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        let read_only: String = sqlx::query_scalar("SHOW transaction_read_only")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();

        let timeout_after: String = sqlx::query_scalar("SHOW statement_timeout")
            .fetch_one(&timed)
            .await
            .unwrap();
        let plan_cache_after: String = sqlx::query_scalar("SHOW plan_cache_mode")
            .fetch_one(&timed)
            .await
            .unwrap();

        assert_eq!(timeout, "5s");
        assert_eq!(plan_cache, "force_custom_plan");
        assert_eq!(isolation, "repeatable read");
        assert_eq!(read_only, "on");
        assert_eq!(timeout_after, "10s");
        assert_eq!(plan_cache_after, "auto");
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_list_read_statement_over_its_timeout_is_504(pool: PgPool) {
        // AC5n, BR5: the local override is still cancelled and maps to 504 `timeout`.
        let mut tx = begin_list_read(&pool).await.unwrap();
        sqlx::query("SET LOCAL statement_timeout = '50ms'")
            .execute(&mut *tx)
            .await
            .unwrap();

        let err = sqlx::query("SELECT pg_sleep(1)")
            .execute(&mut *tx)
            .await
            .unwrap_err();

        assert_eq!(
            app_error(err).into_response().status(),
            StatusCode::GATEWAY_TIMEOUT
        );
    }

    #[test]
    fn pool_waits_at_most_the_acquire_timeout() {
        assert_eq!(pool_options(4).get_acquire_timeout(), ACQUIRE_TIMEOUT);
        assert_eq!(pool_options(4).get_max_connections(), 4);
    }

    #[test]
    fn a_full_or_closed_pool_is_503() {
        for err in [sqlx::Error::PoolTimedOut, sqlx::Error::PoolClosed] {
            assert_eq!(
                app_error(err).into_response().status(),
                StatusCode::SERVICE_UNAVAILABLE
            );
        }
    }

    #[test]
    fn any_other_database_error_is_500() {
        let res = app_error(sqlx::Error::RowNotFound).into_response();
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn every_connection_gets_the_session_timeouts(pool: PgPool) {
        let options = runtime_options(
            pool.connect_options().as_ref().clone(),
            Duration::from_secs(5),
        );
        let timed = PgPoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();

        let statement: String = sqlx::query_scalar("SHOW statement_timeout")
            .fetch_one(&timed)
            .await
            .unwrap();
        let idle: String = sqlx::query_scalar("SHOW idle_in_transaction_session_timeout")
            .fetch_one(&timed)
            .await
            .unwrap();

        assert_eq!(statement, "5s");
        assert_eq!(idle, format!("{}s", IDLE_IN_TRANSACTION_TIMEOUT.as_secs()));
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn a_statement_over_the_timeout_is_cancelled_and_is_504(pool: PgPool) {
        let options = runtime_options(
            pool.connect_options().as_ref().clone(),
            Duration::from_millis(50),
        );
        let timed = PgPoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();

        let err = sqlx::query("SELECT pg_sleep(1)")
            .execute(&timed)
            .await
            .unwrap_err();

        assert_eq!(
            app_error(err).into_response().status(),
            StatusCode::GATEWAY_TIMEOUT
        );
    }

    #[sqlx::test(migrations = "../../apps/core-api/migrations")]
    async fn count_queries_counts_each_statement_of_the_future(pool: PgPool) {
        sqlx::query("SELECT 1").execute(&pool).await.unwrap(); // warm-up

        let ((), count) = count_queries(async {
            sqlx::query("SELECT 1").execute(&pool).await.unwrap();
            sqlx::query("SELECT 2").execute(&pool).await.unwrap();
        })
        .await;

        assert_eq!(count, 2);
    }
}

#[cfg(test)]
mod tenant_tests {
    use sqlx::{Executor, PgPool, postgres::PgPoolOptions};
    use uuid::Uuid;

    use super::{
        RUNTIME_ROLE, STATEMENT_TIMEOUT, begin_account, begin_tenant, ensure_runtime_role,
        runtime_options,
    };

    /// One connection, set up like the API, on a database with one Tenant-owned table and two Tenants.
    async fn exams(pool: &PgPool) -> (PgPool, Uuid, Uuid) {
        pool.execute(
            "CREATE TABLE exams (id UUID PRIMARY KEY DEFAULT uuidv7(), tenant_id UUID NOT NULL, name TEXT NOT NULL);
             ALTER TABLE exams ENABLE ROW LEVEL SECURITY;
             ALTER TABLE exams FORCE ROW LEVEL SECURITY;
             CREATE POLICY exams_tenant ON exams
                 USING (tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid));
             GRANT SELECT, INSERT, UPDATE, DELETE ON exams TO aksara_app;",
        )
        .await
        .unwrap();
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        for (tenant, name) in [(a, "a1"), (a, "a2"), (b, "b1")] {
            sqlx::query("INSERT INTO exams (tenant_id, name) VALUES ($1, $2)")
                .bind(tenant)
                .bind(name)
                .execute(pool)
                .await
                .unwrap();
        }
        let options = runtime_options(pool.connect_options().as_ref().clone(), STATEMENT_TIMEOUT);
        let runtime = PgPoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();
        (runtime, a, b)
    }

    #[sqlx::test]
    async fn a_query_without_a_filter_sees_only_the_tenant_of_the_transaction(pool: PgPool) {
        let (runtime, a, _) = exams(&pool).await;

        let mut tx = begin_tenant(&runtime, a).await.unwrap();
        let names: Vec<String> = sqlx::query_scalar("SELECT name FROM exams ORDER BY name")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        let after: i64 = sqlx::query_scalar("SELECT count(*) FROM exams")
            .fetch_one(&runtime)
            .await
            .unwrap();

        assert_eq!(names, ["a1", "a2"]);
        assert_eq!(after, 0, "the pooled connection keeps no Tenant");
    }

    #[sqlx::test]
    async fn a_write_for_another_tenant_is_refused_or_touches_nothing(pool: PgPool) {
        let (runtime, a, b) = exams(&pool).await;

        let mut tx = begin_tenant(&runtime, a).await.unwrap();
        let changed = sqlx::query("UPDATE exams SET name = 'x' WHERE tenant_id = $1")
            .bind(b)
            .execute(&mut *tx)
            .await
            .unwrap()
            .rows_affected();
        let insert = sqlx::query("INSERT INTO exams (tenant_id, name) VALUES ($1, 'x')")
            .bind(b)
            .execute(&mut *tx)
            .await;

        assert_eq!(changed, 0);
        let code = insert.unwrap_err().into_database_error().unwrap();
        assert_eq!(code.code().as_deref(), Some("42501"));
    }

    #[sqlx::test]
    async fn an_account_transaction_sets_the_account_and_no_tenant(pool: PgPool) {
        let (runtime, _, _) = exams(&pool).await;
        let account = Uuid::now_v7();
        let read = "SELECT nullif(current_setting('app.account_id', true), ''),
                           nullif(current_setting('app.account_email', true), ''),
                           nullif(current_setting('app.tenant_id', true), '')";
        type Settings = (Option<String>, Option<String>, Option<String>);

        let mut tx = begin_account(&runtime, account, "a@example.test")
            .await
            .unwrap();
        let inside: Settings = sqlx::query_as(read).fetch_one(&mut *tx).await.unwrap();
        tx.commit().await.unwrap();
        let after: Settings = sqlx::query_as(read).fetch_one(&runtime).await.unwrap();

        assert_eq!(
            inside,
            (
                Some(account.to_string()),
                Some("a@example.test".to_owned()),
                None
            )
        );
        assert_eq!(
            after,
            (None, None, None),
            "the pooled connection keeps nothing"
        );
    }

    #[sqlx::test]
    async fn a_reset_role_does_not_leave_the_runtime_role(pool: PgPool) {
        let (runtime, _, _) = exams(&pool).await;

        runtime.execute("RESET ROLE").await.unwrap();
        let role: String = sqlx::query_scalar("SELECT current_user::text")
            .fetch_one(&runtime)
            .await
            .unwrap();

        assert_eq!(role, RUNTIME_ROLE);
    }

    #[sqlx::test]
    async fn the_start_check_refuses_a_role_that_escapes_the_policies(pool: PgPool) {
        let (runtime, _, _) = exams(&pool).await;

        assert!(
            ensure_runtime_role(&pool, false).await.is_err(),
            "the owner of the tables"
        );
        ensure_runtime_role(&runtime, false).await.unwrap();
    }

    #[sqlx::test]
    async fn the_strict_check_names_a_login_that_can_switch_to_a_stronger_role(pool: PgPool) {
        let (runtime, _, _) = exams(&pool).await;
        // The roles of a cluster are shared, so read the rule for roles that always exist.
        for (role, escapes) in [("aksara_app", false), ("pg_monitor", false)] {
            let found: bool = sqlx::query_scalar(super::LOGIN_ESCAPES)
                .bind(role)
                .fetch_one(&runtime)
                .await
                .unwrap();
            assert_eq!(found, escapes, "{role}");
        }
        let owner: String = sqlx::query_scalar("SELECT session_user::text")
            .fetch_one(&runtime)
            .await
            .unwrap();
        // A plain role that is a member of the table owner: made and dropped in one transaction.
        let mut tx = pool.begin().await.unwrap();
        tx.execute("CREATE ROLE aksara_test_member NOLOGIN")
            .await
            .unwrap();
        let grant = format!(r#"GRANT "{owner}" TO aksara_test_member"#);
        sqlx::query(sqlx::AssertSqlSafe(grant))
            .execute(&mut *tx)
            .await
            .unwrap();
        let found: bool = sqlx::query_scalar(super::LOGIN_ESCAPES)
            .bind("aksara_test_member")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.rollback().await.unwrap();
        assert!(found, "a member of the owner can switch to it");
    }

    #[sqlx::test]
    async fn the_start_check_refuses_a_superuser_login_when_strict(pool: PgPool) {
        let (runtime, _, _) = exams(&pool).await;
        let superuser: bool =
            sqlx::query_scalar("SELECT rolsuper FROM pg_roles WHERE rolname = session_user")
                .fetch_one(&runtime)
                .await
                .unwrap();

        let strict = ensure_runtime_role(&runtime, true).await;

        assert_eq!(strict.is_err(), superuser);
    }
}
