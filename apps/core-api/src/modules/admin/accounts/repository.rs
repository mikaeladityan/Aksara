//! SQL of the admin accounts module (A05). Reads and writes the tables of admin-auth. Every time
//! comparison uses the database clock. See docs/modules/admin-accounts/data.md.

mod accounts;
mod divisions;
mod options;
mod positions;
mod roles;

use sqlx::PgConnection;

pub(super) use accounts::{
    ListPage, find_account, find_login_failures, holds_all_permissions, insert_account,
    list_accounts, lock_account, reset_account_password, set_account_role, set_account_status,
    unlock_account, update_account_profile,
};
pub(super) use divisions::{
    delete_division, division_has_accounts, division_has_roles, insert_division, list_divisions,
    lock_division, set_division_status, update_division,
};
pub(super) use options::role_options;
pub(super) use positions::{
    close_rank_gap, count_positions, delete_position, find_position, insert_position,
    list_positions, set_position_order, update_position,
};
pub(super) use roles::{
    bump_role_version, count_roles, delete_role, find_role, insert_role, list_chart_roles,
    lock_position, lock_role_chain, replace_role_keys, role_exists, role_is_system, role_keys,
};

/// The tests read the plan of each query.
#[cfg(test)]
pub(super) use accounts::{account_plain_query, account_trigram_query, account_window_query};

/// The one advisory lock key of every BR6 mutation (N1). The trigger function
/// `admin_super_admin_guard` writes the same literal.
pub(super) const ADMIN_SUPER_ADMIN_LOCK_KEY: i64 = 7_243_051_900_001;

/// The one advisory lock of every write of a Division, a Position, or a Role. It is the first lock of
/// each of them (lock order: structure, Super Admin, Division, Position, Role, `Account`, session).
/// It keeps the tree free of a cycle and the ranks free of a double.
pub(super) const ADMIN_STRUCTURE_LOCK_KEY: i64 = 7_243_051_900_002;

/// The trigger message of a write that would leave no Super Admin (N2). that would leave no Super Admin (N2).
const LAST_SUPER_ADMIN_MESSAGE: &str = "last_super_admin";

/// True when the database refused a write on the BR6 trigger. Checked on the commit too.
pub(super) fn is_last_super_admin(error: &sqlx::Error) -> bool {
    matches!(
        error,
        sqlx::Error::Database(db)
            if db.is_check_violation() && db.message() == LAST_SUPER_ADMIN_MESSAGE
    )
}

/// True when the database refused a write on a system record (OR8).
pub(super) fn is_system_record(error: &sqlx::Error) -> bool {
    matches!(
        error,
        sqlx::Error::Database(db)
            if db.is_check_violation() && db.message() == "system_record"
    )
}

/// True when the error is a violation of the named constraint or index (unique or foreign key).
pub(super) fn is_violation_of(error: &sqlx::Error, constraint: &str) -> bool {
    matches!(error, sqlx::Error::Database(db) if db.constraint() == Some(constraint))
}

pub(super) const EMAIL_UNIQUE: &str = "admin_accounts_email_uq";
pub(super) const DIVISION_NAME_UNIQUE: &str = "admin_divisions_sibling_name_uq";
pub(super) const DIVISION_PARENT_FK: &str = "admin_divisions_parent_fk";
pub(super) const POSITION_NAME_UNIQUE: &str = "admin_positions_name_uq";
pub(super) const ROLE_PAIR_UNIQUE: &str = "admin_roles_pair_uq";
pub(super) const ROLE_DIVISION_FK: &str = "admin_roles_division_fk";
pub(super) const ROLE_POSITION_FK: &str = "admin_roles_position_fk";
pub(super) const ACCOUNT_ROLE_FK: &str = "admin_accounts_role_fk";

// ---- Locks and the BR6 count -------------------------------------------------------------

/// First statement of every structure write (D14). Released at commit or rollback.
pub(super) async fn lock_structure(conn: &mut PgConnection) -> sqlx::Result<()> {
    sqlx::query!(
        "SELECT pg_advisory_xact_lock($1) AS \"locked!: ()\"",
        ADMIN_STRUCTURE_LOCK_KEY
    )
    .fetch_one(conn)
    .await?;
    Ok(())
}

/// First statement of every BR6 mutation (N1, D14). Released at commit or rollback.
pub(super) async fn lock_super_admins(conn: &mut PgConnection) -> sqlx::Result<()> {
    sqlx::query!(
        "SELECT pg_advisory_xact_lock($1) AS \"locked!: ()\"",
        ADMIN_SUPER_ADMIN_LOCK_KEY
    )
    .fetch_one(conn)
    .await?;
    Ok(())
}

/// Active Accounts with a settled password on a Role of a system Position (BR6).
pub(super) async fn count_super_admins(conn: &mut PgConnection) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM admin_accounts a
             JOIN admin_roles r ON r.id = a.role_id
             JOIN admin_positions p ON p.id = r.position_id
            WHERE a.status = 'active' AND NOT a.password_reset_required AND p.is_system"#
    )
    .fetch_one(conn)
    .await
}

#[cfg(test)]
mod tests {
    use futures::future::join_all;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::admin::{
        accounts::model::{AccountFilter, AccountRow, AccountSortKey},
        auth::{
            IDLE_SECS,
            test_support::{seed_account, seed_session},
        },
    };
    use platform::{
        db::begin_list_read,
        pagination::{Cursor, CursorPage, SEARCH_WINDOW, Sort, SortDir, SortValue},
        test_support::count_queries,
    };

    fn by(key: AccountSortKey) -> Sort<AccountSortKey> {
        Sort {
            key,
            dir: SortDir::Asc,
        }
    }

    async fn list(
        pool: &PgPool,
        filter: &AccountFilter,
        sort: Sort<AccountSortKey>,
        cursor: Option<&Cursor>,
        limit: u16,
    ) -> Vec<AccountRow> {
        let page = ListPage {
            sort,
            cursor,
            limit,
            idle_secs: IDLE_SECS,
            window: SEARCH_WINDOW,
        };
        let mut tx = begin_list_read(pool).await.unwrap();
        let rows = list_accounts(&mut tx, filter, page).await.unwrap();
        tx.commit().await.unwrap();
        rows
    }

    async fn rename(pool: &PgPool, email: &str, name: &str) {
        sqlx::query("UPDATE admin_accounts SET name = $2 WHERE email = $1")
            .bind(email)
            .bind(name)
            .execute(pool)
            .await
            .unwrap();
    }

    #[sqlx::test]
    async fn accounts_list_runs_one_query(pool: PgPool) {
        // AB12: 50 rows with Role names and session counts are one statement.
        for n in 0..50 {
            let seed = seed_account(&pool, &format!("u{n:02}@example.com"), &[], false).await;
            seed_session(&pool, seed.account_id).await;
        }

        // One pinned, warmed connection: a pool acquire of a dynamic query logs a second event.
        let mut conn = pool.acquire().await.unwrap();
        let filter = AccountFilter::default();
        let sort = by(AccountSortKey::Email);
        let page = ListPage {
            sort,
            cursor: None,
            limit: 50,
            idle_secs: IDLE_SECS,
            window: SEARCH_WINDOW,
        };
        list_accounts(&mut conn, &filter, page).await.unwrap();

        let (rows, statements) = count_queries(list_accounts(&mut conn, &filter, page)).await;
        let rows = rows.unwrap();

        assert_eq!(rows.len(), 50);
        assert_eq!(statements, 1);
        assert!(rows.iter().all(|row| row.live_session_count == 1));
        assert!(
            rows.iter()
                .all(|row| row.position_name.starts_with("Position of "))
        );
    }

    #[sqlx::test]
    async fn the_keyset_page_walks_name_and_created_at_without_a_gap_or_a_repeat(pool: PgPool) {
        for n in 0..5 {
            let email = format!("k{n}@example.com");
            seed_account(&pool, &email, &[], false).await;
            rename(&pool, &email, if n < 3 { "Same" } else { "Other" }).await;
        }

        for key in [AccountSortKey::Name, AccountSortKey::CreatedAt] {
            let sort = by(key);
            let mut seen = Vec::new();
            let mut cursor: Option<Cursor> = None;
            loop {
                let rows = list(&pool, &AccountFilter::default(), sort, cursor.as_ref(), 2).await;
                let page = CursorPage::from_rows(rows, 2, sort, |row| {
                    let value = match key {
                        AccountSortKey::CreatedAt => SortValue::Time(row.created_at),
                        _ => SortValue::Text(row.name.clone()),
                    };
                    (value, row.id)
                })
                .unwrap();
                seen.extend(page.items.iter().map(|row| row.id));
                match page.next_cursor {
                    Some(raw) => cursor = Some(Cursor::decode(&raw, sort).unwrap()),
                    None => break,
                }
            }
            let mut unique = seen.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(seen.len(), 5, "{key:?}");
            assert_eq!(unique.len(), 5, "{key:?}");
        }
    }

    #[sqlx::test]
    async fn q_matches_name_and_email_and_treats_wildcards_as_text(pool: PgPool) {
        seed_account(&pool, "ani@example.com", &[], false).await;
        seed_account(&pool, "budi@example.com", &[], false).await;
        seed_account(&pool, "cici@example.com", &[], false).await;
        rename(&pool, "ani@example.com", "Ani Wijaya").await;
        rename(&pool, "budi@example.com", "Budi 100%").await;
        rename(&pool, "cici@example.com", "Cici").await;
        let q = |text: &str| AccountFilter {
            q: Some(text.to_owned()),
            ..AccountFilter::default()
        };

        let by_name = list(&pool, &q("wijaya"), by(AccountSortKey::Name), None, 10).await;
        let by_email = list(&pool, &q("BUDI@"), by(AccountSortKey::Name), None, 10).await;
        let percent = list(&pool, &q("%"), by(AccountSortKey::Name), None, 10).await;
        let underscore = list(&pool, &q("_"), by(AccountSortKey::Name), None, 10).await;

        assert_eq!(by_name.len(), 1);
        assert_eq!(by_name[0].email, "ani@example.com");
        assert_eq!(by_email.len(), 1);
        assert_eq!(by_email[0].email, "budi@example.com");
        assert_eq!(percent.len(), 1, "only the name with a literal percent");
        assert!(underscore.is_empty());
    }

    #[sqlx::test]
    async fn search_indexes_match_the_design(pool: PgPool) {
        // data.md → Tables: the trigram indexes of the Accounts list, and no index of the old org lists.
        let defs: Vec<String> = sqlx::query_scalar(
            "SELECT regexp_replace(indexdef, '^.* USING ', '') FROM pg_indexes
              WHERE tablename LIKE 'admin\\_%' AND indexname LIKE '%_trgm_idx'
              ORDER BY indexname",
        )
        .fetch_all(&pool)
        .await
        .unwrap();

        assert_eq!(
            defs,
            ["gin (email gin_trgm_ops)", "gin (name gin_trgm_ops)"]
        );
    }

    async fn super_admin(pool: &PgPool, email: &str) -> Uuid {
        seed_account(pool, email, &[], true).await.account_id
    }

    #[sqlx::test]
    async fn the_trigger_rejects_a_raw_update_of_the_last_super_admin(pool: PgPool) {
        let id = super_admin(&pool, "root@example.com").await;

        let error = sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap_err();

        assert!(is_last_super_admin(&error), "{error}");
        let status: String =
            sqlx::query_scalar("SELECT status::text FROM admin_accounts WHERE id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(status, "active");
    }

    #[sqlx::test]
    async fn the_trigger_rejects_a_raw_delete_of_the_last_super_admin(pool: PgPool) {
        let id = super_admin(&pool, "root@example.com").await;

        let error = sqlx::query("DELETE FROM admin_accounts WHERE id = $1")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap_err();

        assert!(is_last_super_admin(&error), "{error}");
    }

    #[sqlx::test]
    async fn parallel_raw_updates_keep_one_super_admin(pool: PgPool) {
        let first = super_admin(&pool, "a@example.com").await;
        let second = super_admin(&pool, "b@example.com").await;

        let results = join_all([first, second].map(|id| {
            let pool = pool.clone();
            async move {
                sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
                    .bind(id)
                    .execute(&pool)
                    .await
            }
        }))
        .await;

        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        let failed = results.iter().find_map(|r| r.as_ref().err()).unwrap();
        assert!(is_last_super_admin(failed), "{failed}");
        let active: i64 =
            sqlx::query_scalar("SELECT count(*) FROM admin_accounts WHERE status = 'active'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(active, 1);
    }
}
