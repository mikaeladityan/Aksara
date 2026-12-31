//! SQL of the admin tables (A05). Every time comparison uses the database clock (`now()`), never
//! the clock of an API instance. See docs/modules/admin-auth/data.md.

pub(super) mod mfa;
mod system;

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

pub(super) use system::ensure_system_role;

use super::model::{
    AccountAuth, AccountStatus, FailureOutcome, NewAccount, NewSession, SessionContext, SessionRow,
};
use crate::modules::admin::ADMIN_SUPER_ADMIN_LOCK_KEY;

/// The hot query: one statement for the session, the `Account`, its Role with the Position and the
/// Division, and the permission keys. A revoked, expired, or idle session, or a suspended `Account`, returns no
/// row (BR6, BR9, BR10).
pub(super) async fn load_session_context(
    db: impl PgExecutor<'_>,
    session_id: Uuid,
    idle_secs: i64,
) -> sqlx::Result<Option<SessionContext>> {
    sqlx::query_as!(
        SessionContext,
        r#"
        SELECT s.id AS session_id,
               a.id AS account_id,
               a.name,
               a.email,
               d.id AS division_id,
               d.name AS division_name,
               p.id AS position_id,
               p.name AS position_name,
               p.rank AS position_rank,
               r.id AS role_id,
               p.is_system AS all_permissions,
               a.password_reset_required,
               EXISTS (SELECT 1 FROM admin_mfa_credentials m
                        WHERE m.account_id = a.id AND m.confirmed_at IS NOT NULL) AS "mfa_enrolled!",
               COALESCE(
                   (SELECT array_agg(rp.permission_key ORDER BY rp.permission_key)
                      FROM admin_role_permissions rp
                     WHERE rp.role_id = r.id),
                   '{}'
               ) AS "permission_keys!",
               (s.last_seen_at < now() - interval '1 minute') AS "needs_touch!"
          FROM admin_sessions s
          JOIN admin_accounts a ON a.id = s.account_id
          JOIN admin_roles r ON r.id = a.role_id
          JOIN admin_positions p ON p.id = r.position_id
          JOIN admin_divisions d ON d.id = r.division_id
         WHERE s.id = $1
           AND s.revoked_at IS NULL
           AND s.expires_at > now()
           AND s.last_seen_at > now() - make_interval(secs => $2::bigint::float8)
           AND a.status = 'active'
        "#,
        session_id,
        idle_secs,
    )
    .fetch_optional(db)
    .await
}

/// Moves `last_seen_at` forward at most once a minute. One conditional statement (D12).
pub(super) async fn touch_session(db: impl PgExecutor<'_>, session_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_sessions SET last_seen_at = now()
          WHERE id = $1 AND last_seen_at < now() - interval '1 minute'",
        session_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Reads the `Account` of this email without a lock, for the password verify that runs before
/// the transaction. `email` is already lower case.
pub(super) async fn find_account_by_email(
    db: impl PgExecutor<'_>,
    email: &str,
) -> sqlx::Result<Option<AccountAuth>> {
    sqlx::query_as!(
        AccountAuth,
        r#"
        SELECT id,
               status AS "status: AccountStatus",
               password_hash,
               password_changed_at,
               COALESCE(locked_until > now(), false) AS "locked!",
               COALESCE(GREATEST(CEIL(EXTRACT(EPOCH FROM (locked_until - now())))::bigint, 0), 0)
                   AS "lock_remaining_secs!"
          FROM admin_accounts
         WHERE email = $1
        "#,
        email,
    )
    .fetch_optional(db)
    .await
}

/// Same as `find_account_by_email`, by id, for the password change.
pub(super) async fn find_account_by_id(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
) -> sqlx::Result<Option<AccountAuth>> {
    sqlx::query_as!(
        AccountAuth,
        r#"
        SELECT id,
               status AS "status: AccountStatus",
               password_hash,
               password_changed_at,
               COALESCE(locked_until > now(), false) AS "locked!",
               COALESCE(GREATEST(CEIL(EXTRACT(EPOCH FROM (locked_until - now())))::bigint, 0), 0)
                   AS "lock_remaining_secs!"
          FROM admin_accounts
         WHERE id = $1
        "#,
        account_id,
    )
    .fetch_optional(db)
    .await
}

/// Takes the BR6 advisory lock, only when the `Account` has a temporary password. That password
/// change clears a column that the BR6 trigger guards, so the lock comes before the rows (D14).
pub(super) async fn lock_super_admins_for_temporary_password(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "SELECT pg_advisory_xact_lock($1) AS \"locked!: ()\" FROM admin_accounts
          WHERE id = $2 AND password_reset_required",
        ADMIN_SUPER_ADMIN_LOCK_KEY,
        account_id,
    )
    .fetch_optional(conn)
    .await?;
    Ok(())
}

/// Locks the `Account` row for the rest of the transaction (N4: lock order is the `Account`
/// first, then its sessions). Login and the password change call it after the verify.
pub(super) async fn lock_account_by_id(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<Option<AccountAuth>> {
    sqlx::query_as!(
        AccountAuth,
        r#"
        SELECT id,
               status AS "status: AccountStatus",
               password_hash,
               password_changed_at,
               COALESCE(locked_until > now(), false) AS "locked!",
               COALESCE(GREATEST(CEIL(EXTRACT(EPOCH FROM (locked_until - now())))::bigint, 0), 0)
                   AS "lock_remaining_secs!"
          FROM admin_accounts
         WHERE id = $1
           FOR UPDATE
        "#,
        account_id,
    )
    .fetch_optional(conn)
    .await
}

/// Counts one wrong password. At `threshold` the `Account` locks for `lock_secs` and the counter
/// restarts at zero, so the next failure after the lock ends counts as the first (BR4). One
/// conditional statement (D12).
pub(super) async fn register_failure(
    conn: &mut PgConnection,
    account_id: Uuid,
    threshold: i32,
    lock_secs: i64,
) -> sqlx::Result<FailureOutcome> {
    let row = sqlx::query!(
        r#"
        UPDATE admin_accounts
           SET failed_login_count = CASE WHEN failed_login_count + 1 >= $2 THEN 0
                                         ELSE failed_login_count + 1 END,
               locked_until = CASE WHEN failed_login_count + 1 >= $2
                                   THEN now() + make_interval(secs => $3::bigint::float8)
                                   ELSE locked_until END,
               updated_at = now()
         WHERE id = $1
        RETURNING (failed_login_count = 0) AS "locked_now!",
                  COALESCE(GREATEST(CEIL(EXTRACT(EPOCH FROM (locked_until - now())))::bigint, 0), 0)
                      AS "lock_remaining_secs!"
        "#,
        account_id,
        threshold,
        lock_secs,
    )
    .fetch_one(conn)
    .await?;
    Ok(FailureOutcome {
        locked_now: row.locked_now,
        lock_remaining_secs: row.lock_remaining_secs,
    })
}

/// A right password: clears the counter and the lock, and stamps the login time.
pub(super) async fn record_login(db: impl PgExecutor<'_>, account_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_accounts
            SET failed_login_count = 0, locked_until = NULL, last_login_at = now(), updated_at = now()
          WHERE id = $1",
        account_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Clears the failure counter after a right code in a signed-in session.
pub(super) async fn clear_failures(db: impl PgExecutor<'_>, account_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_accounts SET failed_login_count = 0, updated_at = now()
          WHERE id = $1 AND failed_login_count > 0",
        account_id,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Replaces the hash after a login when the stored parameters are weaker (BR2). It does not
/// count as a password change.
/// `old_hash` is the hash the login verified; a parallel login that already replaced it wins.
pub(super) async fn rehash_password(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    old_hash: &str,
    password_hash: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_accounts SET password_hash = $3, updated_at = now()
          WHERE id = $1 AND password_hash = $2",
        account_id,
        old_hash,
        password_hash,
    )
    .execute(db)
    .await?;
    Ok(())
}

/// A changed password: new hash, change time, counter and lock cleared.
pub(super) async fn change_password(
    conn: &mut PgConnection,
    account_id: Uuid,
    password_hash: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_accounts
            SET password_hash = $2, password_changed_at = now(),
                failed_login_count = 0, locked_until = NULL, updated_at = now()
          WHERE id = $1",
        account_id,
        password_hash,
    )
    .execute(&mut *conn)
    .await?;
    // BR2: clear the flag. A separate statement that matches no row when the flag is already
    // false, so the BR6 trigger (which fires on this column) runs only when the flag changes.
    sqlx::query!(
        "UPDATE admin_accounts SET password_reset_required = false
          WHERE id = $1 AND password_reset_required",
        account_id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Inserts a session that ends `absolute_secs` from now and returns the stored row, so the token
/// carries the database times. `ip` is text; the database checks it as `inet`.
pub(super) async fn insert_session(
    conn: &mut PgConnection,
    session: &NewSession<'_>,
) -> sqlx::Result<SessionRow> {
    sqlx::query_as!(
        SessionRow,
        r#"
        INSERT INTO admin_sessions (id, account_id, ip, user_agent, expires_at)
        VALUES ($1, $2, $3::text::inet, $4, now() + make_interval(secs => $5::bigint::float8))
        RETURNING id, host(ip) AS ip, user_agent, created_at, last_seen_at, expires_at
        "#,
        session.id,
        session.account_id,
        session.ip,
        session.user_agent,
        session.absolute_secs,
    )
    .fetch_one(conn)
    .await
}

/// Revokes the oldest live sessions of the `Account` above `keep` (BR7). Returns their ids. The
/// stamp and the live check use `clock_timestamp()`, the time the statement runs: `now()` is the
/// start of the caller's transaction, which holds the `Account` lock and may be old (D07).
pub(super) async fn revoke_sessions_above(
    conn: &mut PgConnection,
    account_id: Uuid,
    keep: i64,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        r#"
        UPDATE admin_sessions SET revoked_at = clock_timestamp()
         WHERE id IN (SELECT id FROM admin_sessions
                       WHERE account_id = $1 AND revoked_at IS NULL
                         AND expires_at > clock_timestamp()
                       ORDER BY created_at DESC, id DESC
                      OFFSET $2)
        RETURNING id
        "#,
        account_id,
        keep,
    )
    .fetch_all(conn)
    .await
}

/// Revokes one live session of this `Account`. `false` when it is not found, already revoked,
/// or belongs to another `Account` (S05).
pub(super) async fn revoke_session(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    session_id: Uuid,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_sessions SET revoked_at = now()
          WHERE id = $1 AND account_id = $2 AND revoked_at IS NULL",
        session_id,
        account_id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Revokes every live session of the `Account`. Returns the count. The stamp is
/// `clock_timestamp()`: a sign-in that held the `Account` lock made a session after `now()` (D07).
pub(super) async fn revoke_all_sessions(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "UPDATE admin_sessions SET revoked_at = clock_timestamp()
          WHERE account_id = $1 AND revoked_at IS NULL",
        account_id,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected())
}

/// Revokes every live session of the `Account` except `keep_session_id` (BR8). Returns the count.
/// The stamp is `clock_timestamp()`, as in [`revoke_all_sessions`].
pub(super) async fn revoke_other_sessions(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    keep_session_id: Uuid,
) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "UPDATE admin_sessions SET revoked_at = clock_timestamp()
          WHERE account_id = $1 AND id <> $2 AND revoked_at IS NULL",
        account_id,
        keep_session_id,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

/// Live sessions of the `Account`, newest first, at most `limit`. Live means: not revoked, not
/// expired, not idle.
pub(super) async fn list_live_sessions(
    db: impl PgExecutor<'_>,
    account_id: Uuid,
    idle_secs: i64,
    limit: i64,
) -> sqlx::Result<Vec<SessionRow>> {
    sqlx::query_as!(
        SessionRow,
        r#"
        SELECT id, host(ip) AS ip, user_agent, created_at, last_seen_at, expires_at
          FROM admin_sessions
         WHERE account_id = $1
           AND revoked_at IS NULL
           AND expires_at > now()
           AND last_seen_at > now() - make_interval(secs => $2::bigint::float8)
         ORDER BY created_at DESC, id DESC
         LIMIT $3
        "#,
        account_id,
        idle_secs,
        limit,
    )
    .fetch_all(db)
    .await
}

/// Deletes sessions whose `expires_at` or `revoked_at` is older than `days` days (D11).
pub(super) async fn purge_expired_sessions(
    db: impl PgExecutor<'_>,
    days: i32,
) -> sqlx::Result<u64> {
    let result = sqlx::query!(
        "DELETE FROM admin_sessions
          WHERE expires_at < now() - make_interval(days => $1)
             OR revoked_at < now() - make_interval(days => $1)",
        days,
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

/// Inserts an `Account`. A duplicate email violates `admin_accounts_email_uq`.
pub(super) async fn insert_account(
    conn: &mut PgConnection,
    account: &NewAccount<'_>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO admin_accounts (id, role_id, email, name, password_hash)
         VALUES ($1, $2, $3, $4, $5)",
        account.id,
        account.role_id,
        account.email,
        account.name,
        account.password_hash,
    )
    .execute(conn)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use futures::future::join_all;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::admin::auth::test_support::{
        TEST_PASSWORD_HASH, age_session, seed_account, seed_session, seed_spare_super_admin,
    };
    use platform::test_support::count_queries;

    const IDLE: i64 = 1_800;

    fn is_unique_violation(error: &sqlx::Error, constraint: &str) -> bool {
        matches!(error, sqlx::Error::Database(db) if db.constraint() == Some(constraint))
    }

    #[sqlx::test]
    async fn session_context_holds_the_account_role_and_sorted_raw_keys(pool: PgPool) {
        let seed = seed_account(
            &pool,
            "a@example.com",
            &["z_mod:read", "a_mod:read", "gone:old"],
            false,
        )
        .await;
        let sid = seed_session(&pool, seed.account_id).await;

        let ctx = load_session_context(&pool, sid, IDLE)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(ctx.session_id, sid);
        assert_eq!(ctx.account_id, seed.account_id);
        assert_eq!(ctx.email, "a@example.com");
        assert_eq!(ctx.division_name, "Platform");
        assert_eq!(ctx.position_id, seed.position_id);
        assert_eq!(ctx.role_id, seed.role_id);
        assert!(!ctx.all_permissions);
        // Raw keys, unknown ones included: the mapping to `Permission` ignores them later.
        assert_eq!(
            ctx.permission_keys,
            ["a_mod:read", "gone:old", "z_mod:read"]
        );
        assert!(!ctx.needs_touch);
    }

    #[sqlx::test]
    async fn a_system_role_needs_no_key_rows(pool: PgPool) {
        let seed = seed_account(&pool, "root@example.com", &[], true).await;
        let sid = seed_session(&pool, seed.account_id).await;

        let ctx = load_session_context(&pool, sid, IDLE)
            .await
            .unwrap()
            .unwrap();

        assert!(ctx.all_permissions);
        assert!(ctx.permission_keys.is_empty());
    }

    #[sqlx::test]
    async fn a_removed_permission_row_is_gone_on_the_next_load(pool: PgPool) {
        // AC3 at the loader level (plan N7): the registry has no key yet, so raw keys prove it.
        let seed = seed_account(
            &pool,
            "a@example.com",
            &["a_mod:read", "a_mod:write"],
            false,
        )
        .await;
        let sid = seed_session(&pool, seed.account_id).await;
        let before = load_session_context(&pool, sid, IDLE)
            .await
            .unwrap()
            .unwrap();
        sqlx::query("DELETE FROM admin_role_permissions WHERE permission_key = 'a_mod:write'")
            .execute(&pool)
            .await
            .unwrap();

        let after = load_session_context(&pool, sid, IDLE)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(before.permission_keys, ["a_mod:read", "a_mod:write"]);
        assert_eq!(after.permission_keys, ["a_mod:read"]);
    }

    #[sqlx::test]
    async fn a_dead_session_loads_nothing(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let revoked = seed_session(&pool, seed.account_id).await;
        let expired = seed_session(&pool, seed.account_id).await;
        let idle = seed_session(&pool, seed.account_id).await;
        let live = seed_session(&pool, seed.account_id).await;
        revoke_session(&pool, seed.account_id, revoked)
            .await
            .unwrap();
        age_session(&pool, expired, "3 hours", "2 hours", "-1 hour").await;
        age_session(&pool, idle, "3 hours", "31 minutes", "5 hours").await;

        assert!(
            load_session_context(&pool, revoked, IDLE)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            load_session_context(&pool, expired, IDLE)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            load_session_context(&pool, idle, IDLE)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            load_session_context(&pool, live, IDLE)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            load_session_context(&pool, Uuid::now_v7(), IDLE)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[sqlx::test]
    async fn a_suspended_account_loads_nothing(pool: PgPool) {
        seed_spare_super_admin(&pool).await;
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let sid = seed_session(&pool, seed.account_id).await;
        sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
            .bind(seed.account_id)
            .execute(&pool)
            .await
            .unwrap();

        assert!(
            load_session_context(&pool, sid, IDLE)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[sqlx::test]
    async fn touch_moves_last_seen_at_most_once_a_minute(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let sid = seed_session(&pool, seed.account_id).await;
        age_session(&pool, sid, "10 minutes", "5 minutes", "5 hours").await;
        let stale = load_session_context(&pool, sid, IDLE)
            .await
            .unwrap()
            .unwrap();

        touch_session(&pool, sid).await.unwrap();
        let fresh = load_session_context(&pool, sid, IDLE)
            .await
            .unwrap()
            .unwrap();

        assert!(stale.needs_touch);
        assert!(!fresh.needs_touch);
        // A second touch inside the minute changes nothing.
        let before: time::OffsetDateTime =
            sqlx::query_scalar("SELECT last_seen_at FROM admin_sessions WHERE id = $1")
                .bind(sid)
                .fetch_one(&pool)
                .await
                .unwrap();
        touch_session(&pool, sid).await.unwrap();
        let after: time::OffsetDateTime =
            sqlx::query_scalar("SELECT last_seen_at FROM admin_sessions WHERE id = $1")
                .bind(sid)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(before, after);
    }

    #[sqlx::test]
    async fn the_hot_query_is_one_statement_for_1_and_for_20_keys(pool: PgPool) {
        // T09: the count does not grow with the number of permission keys.
        let one = seed_account(&pool, "one@example.com", &["m_one:read"], false).await;
        let many_keys: Vec<String> = (0..20).map(|i| format!("m_{i}:read")).collect();
        let many_refs: Vec<&str> = many_keys.iter().map(String::as_str).collect();
        let many = seed_account(&pool, "many@example.com", &many_refs, false).await;
        let sid_one = seed_session(&pool, one.account_id).await;
        let sid_many = seed_session(&pool, many.account_id).await;
        load_session_context(&pool, sid_one, IDLE).await.unwrap(); // warm up

        let (ctx_one, count_one) = count_queries(load_session_context(&pool, sid_one, IDLE)).await;
        let (ctx_many, count_many) =
            count_queries(load_session_context(&pool, sid_many, IDLE)).await;

        assert_eq!(ctx_one.unwrap().unwrap().permission_keys.len(), 1);
        assert_eq!(ctx_many.unwrap().unwrap().permission_keys.len(), 20);
        assert_eq!(count_one, 1);
        assert_eq!(count_many, count_one);
    }

    #[sqlx::test]
    async fn find_by_email_finds_the_account_and_ignores_an_unknown_one(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;

        let found = find_account_by_email(&pool, "a@example.com")
            .await
            .unwrap()
            .unwrap();
        let unknown = find_account_by_email(&pool, "nobody@example.com")
            .await
            .unwrap();

        assert_eq!(found.id, seed.account_id);
        assert_eq!(found.status, AccountStatus::Active);
        assert_eq!(found.password_hash, TEST_PASSWORD_HASH);
        assert!(!found.locked);
        assert!(unknown.is_none());
    }

    #[sqlx::test]
    async fn the_fifth_failure_locks_and_the_counter_restarts(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let mut conn = pool.acquire().await.unwrap();

        for _ in 0..4 {
            let outcome = register_failure(&mut conn, seed.account_id, 5, 900)
                .await
                .unwrap();
            assert!(!outcome.locked_now);
        }
        let fifth = register_failure(&mut conn, seed.account_id, 5, 900)
            .await
            .unwrap();
        let account = lock_account_by_id(&mut conn, seed.account_id)
            .await
            .unwrap()
            .unwrap();

        assert!(fifth.locked_now);
        assert!(
            (890..=900).contains(&fifth.lock_remaining_secs),
            "{fifth:?}"
        );
        assert!(account.locked);
        let count: i16 =
            sqlx::query_scalar("SELECT failed_login_count FROM admin_accounts WHERE id = $1")
                .bind(seed.account_id)
                .fetch_one(&mut *conn)
                .await
                .unwrap();
        assert_eq!(count, 0);
    }

    #[sqlx::test]
    async fn a_right_password_clears_the_counter_and_the_lock(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let mut conn = pool.acquire().await.unwrap();
        for _ in 0..5 {
            register_failure(&mut conn, seed.account_id, 5, 900)
                .await
                .unwrap();
        }

        record_login(&pool, seed.account_id).await.unwrap();

        let account = lock_account_by_id(&mut conn, seed.account_id)
            .await
            .unwrap()
            .unwrap();
        assert!(!account.locked);
        let stamped: bool = sqlx::query_scalar(
            "SELECT last_login_at IS NOT NULL FROM admin_accounts WHERE id = $1",
        )
        .bind(seed.account_id)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
        assert!(stamped);
    }

    #[sqlx::test]
    async fn twenty_parallel_failures_lock_exactly_four_times_and_lose_no_count(pool: PgPool) {
        // AB13 / D12: the counter is one conditional UPDATE, so no increment is lost.
        let seed = seed_account(&pool, "a@example.com", &[], false).await;

        let outcomes = join_all((0..20).map(|_| {
            let pool = pool.clone();
            async move {
                let mut conn = pool.acquire().await.unwrap();
                register_failure(&mut conn, seed.account_id, 5, 900)
                    .await
                    .unwrap()
            }
        }))
        .await;

        assert_eq!(outcomes.iter().filter(|o| o.locked_now).count(), 4);
        let count: i16 =
            sqlx::query_scalar("SELECT failed_login_count FROM admin_accounts WHERE id = $1")
                .bind(seed.account_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(count, 0);
    }

    #[sqlx::test]
    async fn insert_session_returns_the_stored_times_and_the_client_values(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let mut conn = pool.acquire().await.unwrap();

        let row = insert_session(
            &mut conn,
            &NewSession {
                id: Uuid::now_v7(),
                account_id: seed.account_id,
                ip: Some("203.0.113.7"),
                user_agent: Some("Mozilla/5.0"),
                absolute_secs: 8 * 3600,
            },
        )
        .await
        .unwrap();

        assert_eq!(row.ip.as_deref(), Some("203.0.113.7"));
        assert_eq!(row.user_agent.as_deref(), Some("Mozilla/5.0"));
        let lifetime = row.expires_at - row.created_at;
        assert_eq!(lifetime.whole_seconds(), 8 * 3600);
    }

    #[sqlx::test]
    async fn insert_session_rejects_a_bad_ip_and_a_long_user_agent(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let mut conn = pool.acquire().await.unwrap();

        let session = |ip, user_agent| NewSession {
            id: Uuid::now_v7(),
            account_id: seed.account_id,
            ip,
            user_agent,
            absolute_secs: 3600,
        };
        let long = "x".repeat(501);
        let bad_ip = insert_session(&mut conn, &session(Some("not an ip"), None)).await;
        let long_agent = insert_session(&mut conn, &session(None, Some(&long))).await;

        assert!(bad_ip.is_err());
        assert!(is_unique_violation(
            &long_agent.unwrap_err(),
            "admin_sessions_user_agent_ck"
        ));
    }

    #[sqlx::test]
    async fn sessions_above_the_cap_are_revoked_oldest_first(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let mut ids = Vec::new();
        for _ in 0..12 {
            ids.push(seed_session(&pool, seed.account_id).await);
        }
        let mut conn = pool.acquire().await.unwrap();

        let revoked = revoke_sessions_above(&mut conn, seed.account_id, 10)
            .await
            .unwrap();

        let mut expected = vec![ids[0], ids[1]];
        expected.sort();
        let mut revoked_sorted = revoked.clone();
        revoked_sorted.sort();
        assert_eq!(revoked_sorted, expected);
        let live = list_live_sessions(&pool, seed.account_id, IDLE, 50)
            .await
            .unwrap();
        assert_eq!(live.len(), 10);
    }

    /// ADR 0010 AC5 (D07): the trim stamps the time it runs, not the start of a long
    /// transaction. The trim waits after its transaction begins; its stamp must come after the wait.
    #[sqlx::test]
    async fn the_session_trim_stamps_the_time_it_runs(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        for _ in 0..11 {
            seed_session(&pool, seed.account_id).await;
        }
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SELECT pg_sleep(0.3)")
            .execute(&mut *tx)
            .await
            .unwrap();
        let after_wait: time::OffsetDateTime = sqlx::query_scalar("SELECT clock_timestamp()")
            .fetch_one(&mut *tx)
            .await
            .unwrap();

        let revoked = revoke_sessions_above(&mut tx, seed.account_id, 10)
            .await
            .unwrap();
        tx.commit().await.unwrap();

        let stamped: time::OffsetDateTime =
            sqlx::query_scalar("SELECT revoked_at FROM admin_sessions WHERE id = $1")
                .bind(revoked[0])
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(
            stamped >= after_wait,
            "revoked_at {stamped} is the transaction start, before {after_wait}"
        );
    }

    #[sqlx::test]
    async fn revoking_a_session_is_scoped_to_its_account(pool: PgPool) {
        let mine = seed_account(&pool, "me@example.com", &[], false).await;
        let other = seed_account(&pool, "other@example.com", &[], false).await;
        let my_session = seed_session(&pool, mine.account_id).await;
        let other_session = seed_session(&pool, other.account_id).await;

        assert!(
            !revoke_session(&pool, mine.account_id, other_session)
                .await
                .unwrap()
        );
        assert!(
            revoke_session(&pool, mine.account_id, my_session)
                .await
                .unwrap()
        );
        assert!(
            !revoke_session(&pool, mine.account_id, my_session)
                .await
                .unwrap()
        );
        assert!(
            load_session_context(&pool, other_session, IDLE)
                .await
                .unwrap()
                .is_some()
        );
    }

    #[sqlx::test]
    async fn revoke_other_sessions_keeps_the_named_one(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let keep = seed_session(&pool, seed.account_id).await;
        let second = seed_session(&pool, seed.account_id).await;
        let third = seed_session(&pool, seed.account_id).await;

        let count = revoke_other_sessions(&pool, seed.account_id, keep)
            .await
            .unwrap();

        assert_eq!(count, 2);
        assert!(
            load_session_context(&pool, keep, IDLE)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            load_session_context(&pool, second, IDLE)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            load_session_context(&pool, third, IDLE)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[sqlx::test]
    async fn the_session_list_has_live_sessions_only_newest_first_and_capped(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let old = seed_session(&pool, seed.account_id).await;
        let revoked = seed_session(&pool, seed.account_id).await;
        let expired = seed_session(&pool, seed.account_id).await;
        let newest = seed_session(&pool, seed.account_id).await;
        revoke_session(&pool, seed.account_id, revoked)
            .await
            .unwrap();
        age_session(&pool, expired, "3 hours", "2 hours", "-1 hour").await;

        let list = list_live_sessions(&pool, seed.account_id, IDLE, 50)
            .await
            .unwrap();
        let capped = list_live_sessions(&pool, seed.account_id, IDLE, 1)
            .await
            .unwrap();

        assert_eq!(list.iter().map(|s| s.id).collect::<Vec<_>>(), [newest, old]);
        assert_eq!(capped.len(), 1);
    }

    #[sqlx::test]
    async fn purge_deletes_by_old_expiry_or_old_revocation_and_keeps_the_rest(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let old_expired = seed_session(&pool, seed.account_id).await;
        let old_revoked_future_expiry = seed_session(&pool, seed.account_id).await;
        let live = seed_session(&pool, seed.account_id).await;
        let revoked_recently = seed_session(&pool, seed.account_id).await;
        age_session(&pool, old_expired, "40 days", "40 days", "-31 days").await;
        age_session(
            &pool,
            old_revoked_future_expiry,
            "40 days",
            "40 days",
            "5 hours",
        )
        .await;
        sqlx::query(
            "UPDATE admin_sessions SET revoked_at = now() - interval '31 days' WHERE id = $1",
        )
        .bind(old_revoked_future_expiry)
        .execute(&pool)
        .await
        .unwrap();
        revoke_session(&pool, seed.account_id, revoked_recently)
            .await
            .unwrap();

        let purged = purge_expired_sessions(&pool, 30).await.unwrap();

        assert_eq!(purged, 2);
        let left: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM admin_sessions ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
        let mut expected = vec![live, revoked_recently];
        expected.sort();
        assert_eq!(left, expected);
    }

    #[sqlx::test]
    async fn password_change_sets_the_hash_the_time_and_clears_the_lock(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let mut conn = pool.acquire().await.unwrap();
        for _ in 0..5 {
            register_failure(&mut conn, seed.account_id, 5, 900)
                .await
                .unwrap();
        }
        let new_hash = TEST_PASSWORD_HASH.to_owned();

        change_password(&mut conn, seed.account_id, &new_hash)
            .await
            .unwrap();

        let account = lock_account_by_id(&mut conn, seed.account_id)
            .await
            .unwrap()
            .unwrap();
        assert!(!account.locked);
        let changed_recently: bool = sqlx::query_scalar("SELECT password_changed_at > now() - interval '1 minute' FROM admin_accounts WHERE id = $1")
            .bind(seed.account_id)
            .fetch_one(&mut *conn)
            .await
            .unwrap();
        assert!(changed_recently);
    }

    #[sqlx::test]
    async fn rehash_replaces_the_hash_and_leaves_the_change_time(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let before: time::OffsetDateTime =
            sqlx::query_scalar("SELECT password_changed_at FROM admin_accounts WHERE id = $1")
                .bind(seed.account_id)
                .fetch_one(&pool)
                .await
                .unwrap();

        rehash_password(
            &pool,
            seed.account_id,
            TEST_PASSWORD_HASH,
            "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$aGFzaA",
        )
        .await
        .unwrap();
        // A second rehash from the same old hash finds it replaced and writes nothing.
        rehash_password(
            &pool,
            seed.account_id,
            TEST_PASSWORD_HASH,
            "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$b3RoZXI",
        )
        .await
        .unwrap();

        let (hash, after): (String, time::OffsetDateTime) = sqlx::query_as(
            "SELECT password_hash, password_changed_at FROM admin_accounts WHERE id = $1",
        )
        .bind(seed.account_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(hash.ends_with("aGFzaA"));
        assert_eq!(before, after);
    }

    #[sqlx::test]
    async fn the_system_role_is_made_once_with_the_first_positions(pool: PgPool) {
        let mut conn = pool.acquire().await.unwrap();

        let first = ensure_system_role(&mut conn).await.unwrap();
        let again = ensure_system_role(&mut conn).await.unwrap();

        assert!(first.is_some());
        assert_eq!(first, again);
        let counts: (i64, i64) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM admin_positions), (SELECT count(*) FROM admin_roles)",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(counts, (5, 1));
    }

    #[sqlx::test]
    async fn account_email_is_unique_and_stored_in_lower_case(pool: PgPool) {
        let seed = seed_account(&pool, "a@example.com", &[], false).await;
        let mut conn = pool.acquire().await.unwrap();
        let new = |id: Uuid, email: &'static str| NewAccount {
            id,
            role_id: seed.role_id,
            email,
            name: "Dup",
            password_hash: TEST_PASSWORD_HASH,
        };

        let duplicate = insert_account(&mut conn, &new(Uuid::now_v7(), "a@example.com")).await;
        let upper = insert_account(&mut conn, &new(Uuid::now_v7(), "B@Example.com")).await;

        assert!(is_unique_violation(
            &duplicate.unwrap_err(),
            "admin_accounts_email_uq"
        ));
        assert!(is_unique_violation(
            &upper.unwrap_err(),
            "admin_accounts_email_ck"
        ));
    }
}
