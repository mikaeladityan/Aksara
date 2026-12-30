//! SQL of the Accounts.

use sqlx::{PgConnection, PgExecutor, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::modules::admin::accounts::model::{
    AccountFilter, AccountLock, AccountRow, AccountSortKey, AccountStatus, NewAccount,
};
use platform::{
    pagination::{Cursor, Sort, SortKey},
    search::escape_like,
};

/// Columns of one `AccountRow`, over the joins. The subquery gives every column a distinct name,
/// so the keyset condition and `ORDER BY` of the outer query are not ambiguous (D05).
const ACCOUNT_SELECT_HEAD: &str = "SELECT * FROM (
    SELECT a.id, a.name, a.email, a.status, a.version,
           COALESCE(a.locked_until > now(), false) AS locked,
           a.password_reset_required,
           (m.confirmed_at IS NOT NULL) AS mfa_enrolled,
           d.id AS division_id, d.name AS division_name,
           p.id AS position_id, p.name AS position_name, r.id AS role_id,
           p.is_system AS all_permissions,
           a.last_login_at, a.created_at,
           s.live AS live_session_count
      FROM admin_accounts a
      JOIN admin_roles r ON r.id = a.role_id
      JOIN admin_positions p ON p.id = r.position_id
      JOIN admin_divisions d ON d.id = r.division_id
      LEFT JOIN admin_mfa_credentials m ON m.account_id = a.id
      LEFT JOIN LATERAL (
          SELECT count(*) AS live FROM admin_sessions x
           WHERE x.account_id = a.id AND x.revoked_at IS NULL AND x.expires_at > now()
             AND x.last_seen_at > now() - make_interval(secs => ";
const ACCOUNT_SELECT_TAIL: &str = "::float8)
      ) s ON true
) t WHERE true";

/// Pushes the Account select with the idle window of a live session bound as `idle_secs`, the
/// value the auth module uses to reject an idle session.
fn push_account_select(qb: &mut QueryBuilder<Postgres>, idle_secs: i64) {
    qb.push(ACCOUNT_SELECT_HEAD)
        .push_bind(idle_secs)
        .push(ACCOUNT_SELECT_TAIL);
}

fn account_select(idle_secs: i64) -> QueryBuilder<Postgres> {
    let mut qb = QueryBuilder::<Postgres>::new("");
    push_account_select(&mut qb, idle_secs);
    qb
}

/// Paging and liveness inputs of `list_accounts`. `window` is the number of sort rows that one
/// search reads before the trigram read (ADR 0011, BR3): `SEARCH_WINDOW` in production.
#[derive(Clone, Copy)]
pub(in crate::modules::admin::accounts) struct ListPage<'a> {
    pub sort: Sort<AccountSortKey>,
    pub cursor: Option<&'a Cursor>,
    pub limit: u16,
    pub idle_secs: i64,
    pub window: i64,
}

/// The plain page of Accounts without `q`: one statement (AB12, D10). `filter.q` is not read.
pub(in crate::modules::admin::accounts) fn account_plain_query(
    filter: &AccountFilter,
    page: ListPage<'_>,
) -> QueryBuilder<Postgres> {
    let ListPage {
        sort,
        cursor,
        limit,
        idle_secs,
        window: _,
    } = page;
    let mut qb = account_select(idle_secs);
    if let Some(status) = filter.status {
        qb.push(" AND t.status = ").push_bind(status);
    }
    if let Some(role_id) = filter.role_id {
        qb.push(" AND t.role_id = ").push_bind(role_id);
    }
    if let Some(cursor) = cursor {
        cursor.push_after(&mut qb, sort);
    }
    sort.push_order_and_limit(&mut qb, limit);
    qb
}

/// Step 1 of a search (ADR 0011, N2): the first `window` Accounts after the cursor in sort order,
/// then their matches. `q` matches name or email; status and Role filter the matches. The
/// full row is read for the page ids only. The search text is `q`; `filter.q` is not read here.
pub(in crate::modules::admin::accounts) fn account_window_query(
    q: &str,
    filter: &AccountFilter,
    page: ListPage<'_>,
) -> QueryBuilder<Postgres> {
    let ListPage {
        sort,
        cursor,
        limit,
        idle_secs,
        window,
    } = page;
    let pattern = escape_like(q);
    let mut qb = QueryBuilder::<Postgres>::new(
        "WITH page AS (SELECT id FROM (
             SELECT id, name, email, status, role_id, created_at
               FROM admin_accounts WHERE TRUE",
    );
    if let Some(cursor) = cursor {
        cursor.push_after(&mut qb, sort);
    }
    sort.push_order(&mut qb);
    qb.push(" LIMIT ").push_bind(window);
    qb.push(") w WHERE (w.name ILIKE '%' || ")
        .push_bind(pattern.clone())
        .push(" || '%' OR w.email ILIKE '%' || ")
        .push_bind(pattern)
        .push(" || '%')");
    if let Some(status) = filter.status {
        qb.push(" AND w.status = ").push_bind(status);
    }
    if let Some(role_id) = filter.role_id {
        qb.push(" AND w.role_id = ").push_bind(role_id);
    }
    sort.push_order_and_limit(&mut qb, limit);
    qb.push(")");
    push_account_select(&mut qb, idle_secs);
    qb.push(" AND t.id IN (SELECT id FROM page)");
    sort.push_order_and_limit(&mut qb, limit);
    qb
}

/// Step 2 of a search (ADR 0011, N2): every match, read through the trigram indexes, sorted, and
/// cut to `limit + 1` ids. It reads the same snapshot as step 1 (`begin_list_read`). The search
/// text is `q`; `filter.q` is not read here.
pub(in crate::modules::admin::accounts) fn account_trigram_query(
    q: &str,
    filter: &AccountFilter,
    page: ListPage<'_>,
) -> QueryBuilder<Postgres> {
    let ListPage {
        sort,
        cursor,
        limit,
        idle_secs,
        window: _,
    } = page;
    let pattern = escape_like(q);
    let mut qb = QueryBuilder::<Postgres>::new("WITH hits AS MATERIALIZED (SELECT id, ");
    qb.push(sort.key.column())
        .push(" FROM admin_accounts WHERE (name ILIKE '%' || ")
        .push_bind(pattern.clone())
        .push(" || '%' OR email ILIKE '%' || ")
        .push_bind(pattern)
        .push(" || '%')");
    if let Some(status) = filter.status {
        qb.push(" AND status = ").push_bind(status);
    }
    if let Some(role_id) = filter.role_id {
        qb.push(" AND role_id = ").push_bind(role_id);
    }
    if let Some(cursor) = cursor {
        cursor.push_after(&mut qb, sort);
    }
    qb.push("), page AS (SELECT id FROM hits");
    sort.push_order_and_limit(&mut qb, limit);
    qb.push(")");
    push_account_select(&mut qb, idle_secs);
    qb.push(" AND t.id IN (SELECT id FROM page)");
    sort.push_order_and_limit(&mut qb, limit);
    qb
}

/// One page of Accounts (AB12, ADR 0011). Without `q`: one statement. With `q`: step 1, then step
/// 2 only when step 1 holds fewer than `limit + 1` matches. At most two statements (D09).
pub(in crate::modules::admin::accounts) async fn list_accounts(
    conn: &mut PgConnection,
    filter: &AccountFilter,
    page: ListPage<'_>,
) -> sqlx::Result<Vec<AccountRow>> {
    let Some(q) = filter.q.as_deref() else {
        let mut plain = account_plain_query(filter, page);
        return plain.build_query_as::<AccountRow>().fetch_all(conn).await;
    };
    let mut window = account_window_query(q, filter, page);
    let rows = window
        .build_query_as::<AccountRow>()
        .fetch_all(&mut *conn)
        .await?;
    if rows.len() > usize::from(page.limit) {
        return Ok(rows);
    }
    let mut trigram = account_trigram_query(q, filter, page);
    trigram.build_query_as::<AccountRow>().fetch_all(conn).await
}

/// One Account with its joins, or `None`.
pub(in crate::modules::admin::accounts) async fn find_account(
    db: impl PgExecutor<'_>,
    id: Uuid,
    idle_secs: i64,
) -> sqlx::Result<Option<AccountRow>> {
    let mut qb = account_select(idle_secs);
    qb.push(" AND t.id = ").push_bind(id);
    qb.build_query_as::<AccountRow>().fetch_optional(db).await
}

/// Locks the `Account` row (N1: after the advisory lock and the Role row).
pub(in crate::modules::admin::accounts) async fn lock_account(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<AccountLock>> {
    sqlx::query_as!(
        AccountLock,
        r#"SELECT id, status AS "status: AccountStatus", role_id, email, name, version
             FROM admin_accounts WHERE id = $1 FOR UPDATE"#,
        id,
    )
    .fetch_optional(conn)
    .await
}

/// Inserts an `Account` with the flag set (BR1). A duplicate email violates `EMAIL_UNIQUE`.
pub(in crate::modules::admin::accounts) async fn insert_account(
    conn: &mut PgConnection,
    account: &NewAccount<'_>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO admin_accounts (id, role_id, email, name, password_hash,
                                     password_reset_required)
         VALUES ($1, $2, $3, $4, $5, true)",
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

/// Changes name and email and adds 1 to the `version`; `None` keeps the stored value. `false` means no row
/// matched `id` at `version`: the write is stale (BR24, D12).
pub(in crate::modules::admin::accounts) async fn update_account_profile(
    conn: &mut PgConnection,
    id: Uuid,
    version: i32,
    name: Option<&str>,
    email: Option<&str>,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_accounts
            SET name = COALESCE($2, name), email = COALESCE($3, email),
                version = version + 1, updated_at = now()
          WHERE id = $1 AND version = $4",
        id,
        name,
        email,
        version,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Moves the Account and adds 1 to the `version`. `false` means the write is stale (BR24, D12).
pub(in crate::modules::admin::accounts) async fn set_account_role(
    conn: &mut PgConnection,
    id: Uuid,
    version: i32,
    role_id: Uuid,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE admin_accounts
            SET role_id = $2, version = version + 1, updated_at = now()
          WHERE id = $1 AND version = $3",
        id,
        role_id,
        version,
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub(in crate::modules::admin::accounts) async fn set_account_status(
    conn: &mut PgConnection,
    id: Uuid,
    status: AccountStatus,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_accounts SET status = $2, version = version + 1, updated_at = now() WHERE id = $1",
        id,
        status as AccountStatus,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// The failure counter and the lock end of an `Account`, for the audit `before` object. The lock
/// end is text, so the payload keeps the database clock value as is.
pub(in crate::modules::admin::accounts) async fn find_login_failures(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<(i16, Option<String>)>> {
    let row = sqlx::query!(
        "SELECT failed_login_count, locked_until::text AS locked_until
           FROM admin_accounts WHERE id = $1",
        id,
    )
    .fetch_optional(conn)
    .await?;
    Ok(row.map(|r| (r.failed_login_count, r.locked_until)))
}

/// Clears the failure counter and the lock (BR4).
pub(in crate::modules::admin::accounts) async fn unlock_account(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_accounts
            SET failed_login_count = 0, locked_until = NULL, updated_at = now()
          WHERE id = $1",
        id,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// A temporary password: new hash and revision, flag set, counter and lock cleared (BR3).
pub(in crate::modules::admin::accounts) async fn reset_account_password(
    conn: &mut PgConnection,
    id: Uuid,
    password_hash: &str,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE admin_accounts
            SET password_hash = $2, password_changed_at = now(), password_reset_required = true,
                failed_login_count = 0, locked_until = NULL, updated_at = now()
          WHERE id = $1",
        id,
        password_hash,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// True when this `Account` sits on a system Role (BR8). The caller's own Role decides, read inside the
/// mutation's transaction.
pub(in crate::modules::admin::accounts) async fn holds_all_permissions(
    conn: &mut PgConnection,
    account_id: Uuid,
) -> sqlx::Result<bool> {
    let flag = sqlx::query_scalar!(
        "SELECT p.is_system FROM admin_accounts a
           JOIN admin_roles r ON r.id = a.role_id
           JOIN admin_positions p ON p.id = r.position_id
          WHERE a.id = $1",
        account_id,
    )
    .fetch_optional(conn)
    .await?;
    Ok(flag.unwrap_or(false))
}
