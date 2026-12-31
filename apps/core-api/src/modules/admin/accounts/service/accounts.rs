//! Account rules: create, edit, Role change, suspend, reactivate, unlock, operator password
//! reset, end sessions (BR1 to BR8, BR14; plan N1, N4, N5).

use secrecy::SecretString;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    AdminAccountsService, decode_cursor, record, reject_own_account, require_row, trimmed,
    violation_as,
};
use crate::{
    modules::admin::{
        accounts::{
            error::AdminAccountsError,
            model::{
                AccountFilter, AccountLock, AccountRow, AccountSortKey, AccountStatus, NewAccount,
            },
            repository,
        },
        auth::{AdminAuthService, IDLE_SECS},
    },
    permission::{Actor, Permission},
};
use platform::{
    db::begin_list_read,
    pagination::{CursorPage, SEARCH_WINDOW, Sort, SortValue},
};

/// Fields of `POST /admin/accounts` (BR1).
pub(in crate::modules::admin::accounts) struct CreateAccount<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub password: SecretString,
    pub role_id: Uuid,
}

pub(super) fn status_name(status: AccountStatus) -> &'static str {
    match status {
        AccountStatus::Active => "active",
        AccountStatus::Suspended => "suspended",
    }
}

fn account_value(key: AccountSortKey, row: &AccountRow) -> SortValue {
    match key {
        AccountSortKey::Name => SortValue::Text(row.name.clone()),
        AccountSortKey::Email => SortValue::Text(row.email.clone()),
        AccountSortKey::CreatedAt => SortValue::Time(row.created_at),
    }
}

impl AdminAccountsService {
    pub(in crate::modules::admin::accounts) async fn list_accounts(
        &self,
        filter: &AccountFilter,
        sort: Sort<AccountSortKey>,
        cursor: Option<&str>,
        limit: u16,
    ) -> Result<CursorPage<AccountRow>, AdminAccountsError> {
        let cursor = decode_cursor(cursor, sort)?;
        let page = repository::ListPage {
            sort,
            cursor: cursor.as_ref(),
            limit,
            idle_secs: IDLE_SECS,
            window: SEARCH_WINDOW,
        };
        // One snapshot, one statement timeout, one plan per statement (ADR 0011, BR2, BR5).
        let mut tx = begin_list_read(&self.db).await?;
        let rows = repository::list_accounts(&mut tx, filter, page).await?;
        tx.commit().await?;
        Ok(CursorPage::from_rows(rows, limit, sort, |row| {
            (account_value(sort.key, row), row.id)
        })?)
    }

    pub(in crate::modules::admin::accounts) async fn account(
        &self,
        id: Uuid,
    ) -> Result<AccountRow, AdminAccountsError> {
        require_row(repository::find_account(&self.db, id, IDLE_SECS).await?)
    }

    /// Locks an `Account` that the actor may act on. BR8: a target on a system Role needs a Super
    /// Admin actor (AB15); any other target needs an actor that holds every key of the target,
    /// because a new password or email takes the target over. Every method that acts on another
    /// `Account` locks it here. Returns the locked row. A key set change of the Role that commits after
    /// this check does not matter: the result equals the action first, then the key set change.
    pub(super) async fn lock_account_for(
        tx: &mut PgConnection,
        actor: &Actor,
        id: Uuid,
    ) -> Result<AccountLock, AdminAccountsError> {
        let current = repository::lock_account(tx, id)
            .await?
            .ok_or(AdminAccountsError::NotFound("account"))?;
        if repository::role_is_system(tx, current.role_id).await? {
            Self::require_super_actor_at(tx, actor, "account_id").await?;
        } else {
            Self::require_role_keys(tx, actor, current.role_id, "account_id").await?;
        }
        Ok(current)
    }

    /// BR8: the actor holds every key of this Role, unless it is a Super Admin. `path` names the
    /// field of the 403 detail rows.
    async fn require_role_keys(
        tx: &mut PgConnection,
        actor: &Actor,
        role_id: Uuid,
        path: &'static str,
    ) -> Result<(), AdminAccountsError> {
        if actor.is_system() {
            return Ok(());
        }
        let keys: Vec<String> = repository::role_keys(&mut *tx, role_id)
            .await?
            .into_iter()
            // A stored key that is not an Admin key is neither granted nor required (S20).
            .filter(|key| Permission::admin_from_key(key).is_some_and(|p| !actor.has(p)))
            .collect();
        if keys.is_empty() || repository::holds_all_permissions(tx, actor.user_id()).await? {
            return Ok(());
        }
        Err(AdminAccountsError::NotHeld { path, keys })
    }

    /// Locks the target Role and its Division and checks OR6 and BR8 for an assignment. Returns
    /// nothing: the caller only needs the checks.
    async fn check_assignable(
        tx: &mut PgConnection,
        actor: &Actor,
        role_id: Uuid,
    ) -> Result<(), AdminAccountsError> {
        let role = repository::lock_role_chain(tx, role_id)
            .await?
            .ok_or(AdminAccountsError::NotFound("role"))?;
        if !role.division_active {
            return Err(AdminAccountsError::Inactive);
        }
        if role.is_system {
            Self::require_super_actor(tx, actor).await?;
        } else {
            Self::require_role_keys(tx, actor, role_id, "role_id").await?;
        }
        Ok(())
    }

    /// Creates an Account with an operator-set first password and the reset flag (BR1).
    pub(in crate::modules::admin::accounts) async fn create_account_with(
        &self,
        actor: &Actor,
        input: CreateAccount<'_>,
    ) -> Result<AccountRow, AdminAccountsError> {
        let CreateAccount {
            name,
            email,
            password,
            role_id,
        } = input;
        let name = trimmed(name, "name")?;
        let email = trimmed(email, "email")?.to_lowercase();
        // The hash runs before the transaction: no row lock is held across Argon2 (S22).
        let hash = AdminAuthService::hash_password(password, &email, name).await?;
        let id = Uuid::now_v7();
        let mut tx = self.db.begin().await?;
        repository::lock_super_admins(&mut tx).await?;
        Self::check_assignable(&mut tx, actor, role_id).await?;
        let account = NewAccount {
            id,
            role_id,
            email: &email,
            name,
            password_hash: &hash,
        };
        repository::insert_account(&mut tx, &account)
            .await
            .map_err(|e| {
                violation_as(e, repository::EMAIL_UNIQUE, AdminAccountsError::EmailTaken)
            })?;
        let payload = json!({
            "after": { "name": name, "email": email, "role_id": role_id,
                       "password_reset_required": true },
        });
        record(&mut tx, actor, "admin_accounts.account_create", id, payload).await?;
        let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
        tx.commit().await?;
        require_row(row)
    }

    /// Edits name and email at the `version` that the caller read (BR24). After the 404 and the 403 of
    /// BR8, another `version` is `StaleVersion` and nothing changes.
    pub(in crate::modules::admin::accounts) async fn update_account(
        &self,
        actor: &Actor,
        (id, version): (Uuid, i32),
        name: Option<&str>,
        email: Option<&str>,
    ) -> Result<AccountRow, AdminAccountsError> {
        reject_own_account(actor, id)?;
        let name = name.map(|n| trimmed(n, "name")).transpose()?;
        let email = email
            .map(|e| trimmed(e, "email").map(str::to_lowercase))
            .transpose()?;
        if name.is_none() && email.is_none() {
            return Err(AdminAccountsError::Invalid {
                field: "name",
                code: "required",
            });
        }
        let mut tx = self.db.begin().await?;
        let current = Self::lock_account_for(&mut tx, actor, id).await?;
        if current.version != version {
            return Err(AdminAccountsError::StaleVersion);
        }
        // BR24: a value equal to the stored one is no change.
        let name = name.filter(|n| *n != current.name);
        let email = email.filter(|e| *e != current.email);
        if name.is_none() && email.is_none() {
            let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
            tx.commit().await?;
            return require_row(row);
        }
        let written =
            repository::update_account_profile(&mut tx, id, version, name, email.as_deref())
                .await
                .map_err(|e| {
                    violation_as(e, repository::EMAIL_UNIQUE, AdminAccountsError::EmailTaken)
                })?;
        if !written {
            return Err(AdminAccountsError::StaleVersion);
        }
        let payload = json!({
            "before": { "name": name.map(|_| &current.name), "email": email.as_ref().map(|_| &current.email) },
            "after": { "name": name, "email": email },
        });
        record(&mut tx, actor, "admin_accounts.account_update", id, payload).await?;
        let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
        tx.commit().await?;
        require_row(row)
    }

    /// Moves an Account onto another Role at the `version` that the caller read (BR5, BR6, BR7,
    /// BR8, OR6, BR24).
    pub(in crate::modules::admin::accounts) async fn move_account(
        &self,
        actor: &Actor,
        (id, version): (Uuid, i32),
        role_id: Uuid,
        reason: &str,
    ) -> Result<AccountRow, AdminAccountsError> {
        reject_own_account(actor, id)?;
        let reason = trimmed(reason, "reason")?;
        let mut tx = self.db.begin().await?;
        repository::lock_super_admins(&mut tx).await?;
        Self::check_assignable(&mut tx, actor, role_id).await?;
        let current = Self::lock_account_for(&mut tx, actor, id).await?;
        if current.version != version {
            return Err(AdminAccountsError::StaleVersion);
        }
        if current.role_id == role_id {
            // BR24: the same Role is no change: no write, no audit row, the same `version`.
            let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
            tx.commit().await?;
            return require_row(row);
        }
        if !repository::set_account_role(&mut tx, id, version, role_id).await? {
            return Err(AdminAccountsError::StaleVersion);
        }
        Self::require_a_super_admin(&mut tx).await?;
        let payload = json!({
            "reason": reason,
            "before": { "role_id": current.role_id },
            "after": { "role_id": role_id },
        });
        record(&mut tx, actor, "admin_accounts.account_role", id, payload).await?;
        let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
        tx.commit().await?;
        require_row(row)
    }

    /// Suspends an Account and ends its sessions in one transaction (BR4, BR5, BR6).
    pub(in crate::modules::admin::accounts) async fn suspend_account(
        &self,
        actor: &Actor,
        id: Uuid,
        reason: &str,
    ) -> Result<AccountRow, AdminAccountsError> {
        reject_own_account(actor, id)?;
        let reason = trimmed(reason, "reason")?;
        let mut tx = self.db.begin().await?;
        repository::lock_super_admins(&mut tx).await?;
        let current = Self::lock_account_for(&mut tx, actor, id).await?;
        if current.status == AccountStatus::Suspended {
            return Err(AdminAccountsError::InvalidState(
                "the Account is already suspended",
            ));
        }
        repository::set_account_status(&mut tx, id, AccountStatus::Suspended).await?;
        Self::require_a_super_admin(&mut tx).await?;
        let revoked = AdminAuthService::revoke_all_sessions(&mut tx, id).await?;
        let payload = json!({
            "reason": reason,
            "before": { "status": status_name(current.status) },
            "after": { "status": "suspended", "revoked_sessions": revoked },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.account_suspend",
            id,
            payload,
        )
        .await?;
        let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
        tx.commit().await?;
        require_row(row)
    }

    /// Sets a suspended Account active again. Revokes nothing (BR4).
    pub(in crate::modules::admin::accounts) async fn reactivate_account(
        &self,
        actor: &Actor,
        id: Uuid,
        reason: &str,
    ) -> Result<AccountRow, AdminAccountsError> {
        let reason = trimmed(reason, "reason")?;
        let mut tx = self.db.begin().await?;
        // The BR6 trigger takes this lock at COMMIT, so take it before the rows (D14).
        repository::lock_super_admins(&mut tx).await?;
        let current = Self::lock_account_for(&mut tx, actor, id).await?;
        if current.status == AccountStatus::Active {
            return Err(AdminAccountsError::InvalidState(
                "the Account is already active",
            ));
        }
        repository::set_account_status(&mut tx, id, AccountStatus::Active).await?;
        let payload = json!({
            "reason": reason,
            "before": { "status": status_name(current.status) },
            "after": { "status": "active" },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.account_reactivate",
            id,
            payload,
        )
        .await?;
        let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
        tx.commit().await?;
        require_row(row)
    }
}

#[cfg(test)]
mod tests {
    use std::{net::IpAddr, sync::Arc};

    use futures::future::join_all;
    use secrecy::SecretString;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::super::{ResetPassword, test_support::*};
    use super::*;
    use crate::{
        modules::admin::{
            accounts::{
                error::AdminAccountsError as E,
                model::{AccountFilter, AccountStatus},
            },
            auth::{
                IDLE_SECS,
                test_support::{BrokenStore, seed_account, seed_role, seed_session},
            },
        },
        permission::Permission,
    };
    use platform::{
        db::begin_list_read,
        pagination::{Cursor, SEARCH_WINDOW, SortDir},
        search::escape_like,
        test_support::count_queries,
    };
    use sqlx::{PgConnection, Postgres, QueryBuilder};

    /// Flat-argument forms of the two struct-taking methods, so a test reads as one line.
    #[allow(
        clippy::too_many_arguments,
        reason = "test shim: the production methods take a struct (G12)"
    )]
    trait FlatCalls {
        async fn create_account(
            &self,
            actor: &Actor,
            name: &str,
            email: &str,
            password: SecretString,
            role_id: Uuid,
        ) -> Result<AccountRow, E>;

        async fn reset_password(
            &self,
            actor: &Actor,
            id: Uuid,
            password: SecretString,
            reason: &str,
            ip: Option<IpAddr>,
        ) -> Result<AccountRow, E>;
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "test shim: the production methods take a struct (G12)"
    )]
    impl FlatCalls for AdminAccountsService {
        async fn create_account(
            &self,
            actor: &Actor,
            name: &str,
            email: &str,
            password: SecretString,
            role_id: Uuid,
        ) -> Result<AccountRow, E> {
            let input = CreateAccount {
                name,
                email,
                password,
                role_id,
            };
            self.create_account_with(actor, input).await
        }

        async fn reset_password(
            &self,
            actor: &Actor,
            id: Uuid,
            password: SecretString,
            reason: &str,
            ip: Option<IpAddr>,
        ) -> Result<AccountRow, E> {
            let input = ResetPassword {
                password,
                reason,
                ip,
            };
            self.reset_password_with(actor, id, input).await
        }
    }

    const WHY: &str = "needed for the audit";
    const PASSWORD: &str = "a long temporary password";
    const WRITE: [Permission; 2] = [Permission::AdminAccountsWrite, Permission::AdminOrgWrite];

    fn password() -> SecretString {
        SecretString::from(PASSWORD.to_owned())
    }

    fn ip(text: &str) -> Option<IpAddr> {
        Some(text.parse().unwrap())
    }

    /// An operator that writes Accounts and the org, and a plain target Account. No Super Admin
    /// exists: the BR6 tests add the ones they need.
    async fn operator_only(pool: &PgPool) -> (Actor, Uuid) {
        let (operator, _) = limited_actor(pool, "ops@example.com", &WRITE).await;
        let target = seed_account(pool, "target@example.com", &[], false).await;
        (operator, target.account_id)
    }

    /// A Super Admin that no test touches, so a BR6 count stays above zero.
    async fn keep_a_super_admin(pool: &PgPool) {
        seed_account(pool, "spare-root@example.com", &[], true).await;
    }

    /// `operator_only` plus the spare Super Admin.
    async fn operator_and_target(pool: &PgPool) -> (Actor, Uuid) {
        keep_a_super_admin(pool).await;
        operator_only(pool).await
    }

    async fn column<T>(pool: &PgPool, sql: &'static str, id: Uuid) -> T
    where
        T: for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + Unpin,
    {
        sqlx::query_scalar(sql)
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    async fn live_sessions(pool: &PgPool, id: Uuid) -> i64 {
        column(
            pool,
            "SELECT count(*) FROM admin_sessions WHERE account_id = $1 AND revoked_at IS NULL",
            id,
        )
        .await
    }

    async fn active_super_admins(pool: &PgPool) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM admin_accounts a
               JOIN admin_roles r ON r.id = a.role_id
               JOIN admin_positions p ON p.id = r.position_id
              WHERE a.status = 'active' AND NOT a.password_reset_required AND p.is_system",
        )
        .fetch_one(pool)
        .await
        .unwrap()
    }

    #[sqlx::test]
    async fn a_created_account_has_the_reset_flag_a_hash_and_an_audit_row(pool: PgPool) {
        // BR1, BR13.
        let svc = service(&pool);
        let (operator, seed) = limited_actor(&pool, "ops@example.com", &WRITE).await;

        let row = svc
            .create_account(
                &operator,
                "  New Admin ",
                " New@Example.COM ",
                password(),
                seed.role_id,
            )
            .await
            .unwrap();

        assert_eq!(
            (row.name.as_str(), row.email.as_str()),
            ("New Admin", "new@example.com")
        );
        assert!(row.password_reset_required);
        let hash: String = column(
            &pool,
            "SELECT password_hash FROM admin_accounts WHERE id = $1",
            row.id,
        )
        .await;
        assert!(hash.starts_with("$argon2id$"));
        assert_eq!(audit_count(&pool, "admin_accounts.account_create").await, 1);
    }

    #[sqlx::test]
    async fn parallel_creates_with_one_email_give_one_201(pool: PgPool) {
        // AB9.
        let svc = service(&pool);
        let (operator, seed) = limited_actor(&pool, "ops@example.com", &WRITE).await;

        let results = join_all((0..2).map(|_| {
            let (svc, operator) = (svc.clone(), operator.clone());
            async move {
                svc.create_account(
                    &operator,
                    "Twin",
                    "twin@example.com",
                    password(),
                    seed.role_id,
                )
                .await
            }
        }))
        .await;

        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        assert!(matches!(
            results.iter().find_map(|r| r.as_ref().err()),
            Some(E::EmailTaken)
        ));
    }

    #[sqlx::test]
    async fn create_and_move_onto_a_role_of_a_hidden_division_are_409(pool: PgPool) {
        // OR6, BR10.
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        let role = seed_role(&pool, "Lab", "Tech").await;
        sqlx::query("UPDATE admin_divisions SET status = 'inactive' WHERE name = 'Lab'")
            .execute(&pool)
            .await
            .unwrap();

        let create = svc
            .create_account(&operator, "A", "a@example.com", password(), role)
            .await
            .unwrap_err();
        let moved = svc
            .move_account(&operator, (target, 1), role, WHY)
            .await
            .unwrap_err();
        let unknown = svc
            .move_account(&operator, (target, 1), Uuid::now_v7(), WHY)
            .await
            .unwrap_err();

        assert!(matches!(create, E::Inactive), "{create}");
        assert!(matches!(moved, E::Inactive), "{moved}");
        assert!(matches!(unknown, E::NotFound("role")), "{unknown}");
    }

    #[sqlx::test]
    async fn a_system_role_needs_a_super_admin_actor_on_create_and_move(pool: PgPool) {
        // BR8, AB2.
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        let (_, root) = super_actor(&pool, "root@example.com").await;

        let create = svc
            .create_account(&operator, "A", "a@example.com", password(), root.role_id)
            .await
            .unwrap_err();
        let moved = svc
            .move_account(&operator, (target, 1), root.role_id, WHY)
            .await
            .unwrap_err();

        assert!(
            matches!(
                create,
                E::NotHeld {
                    path: "all_permissions",
                    ..
                }
            ),
            "{create}"
        );
        assert!(
            matches!(
                moved,
                E::NotHeld {
                    path: "all_permissions",
                    ..
                }
            ),
            "{moved}"
        );
    }

    #[sqlx::test]
    async fn a_move_changes_the_role_and_audits_before_and_after(pool: PgPool) {
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        let (_, seed) = limited_actor(&pool, "other@example.com", &[]).await;

        let row = svc
            .move_account(&operator, (target, 1), seed.role_id, WHY)
            .await
            .unwrap();

        assert_eq!(row.role_id, seed.role_id);
        let payload = audit_payload(&pool, "admin_accounts.account_role").await;
        assert_eq!(payload["reason"], WHY);
        assert_eq!(payload["after"]["role_id"], seed.role_id.to_string());
        assert!(payload["before"]["role_id"].is_string());
    }

    #[sqlx::test]
    async fn an_edit_changes_name_and_email_and_a_taken_email_is_409(pool: PgPool) {
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        seed_account(&pool, "taken@example.com", &[], false).await;

        let row = svc
            .update_account(
                &operator,
                (target, 1),
                Some("Renamed"),
                Some("Fresh@Example.com"),
            )
            .await
            .unwrap();
        let taken = svc
            .update_account(
                &operator,
                (target, row.version),
                None,
                Some("taken@example.com"),
            )
            .await
            .unwrap_err();

        assert_eq!(
            (row.name.as_str(), row.email.as_str()),
            ("Renamed", "fresh@example.com")
        );
        assert!(matches!(taken, E::EmailTaken), "{taken}");
        assert_eq!(audit_count(&pool, "admin_accounts.account_update").await, 1);
    }

    #[sqlx::test]
    async fn suspend_revokes_every_session(pool: PgPool) {
        // AB5, AC5, BR4.
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        seed_session(&pool, target).await;
        seed_session(&pool, target).await;

        let row = svc.suspend_account(&operator, target, WHY).await.unwrap();

        assert_eq!(row.status, AccountStatus::Suspended);
        assert_eq!(live_sessions(&pool, target).await, 0);
        assert_eq!(
            audit_payload(&pool, "admin_accounts.account_suspend").await["reason"],
            WHY
        );
    }

    #[sqlx::test]
    async fn reactivate_revokes_nothing_and_a_repeat_is_invalid_state(pool: PgPool) {
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        svc.suspend_account(&operator, target, WHY).await.unwrap();
        seed_session(&pool, target).await;

        let row = svc
            .reactivate_account(&operator, target, WHY)
            .await
            .unwrap();
        let again = svc
            .reactivate_account(&operator, target, WHY)
            .await
            .unwrap_err();
        let suspended_twice = {
            svc.suspend_account(&operator, target, WHY).await.unwrap();
            svc.suspend_account(&operator, target, WHY)
                .await
                .unwrap_err()
        };

        assert_eq!(row.status, AccountStatus::Active);
        assert!(matches!(again, E::InvalidState(_)), "{again}");
        assert!(
            matches!(suspended_twice, E::InvalidState(_)),
            "{suspended_twice}"
        );
    }

    #[sqlx::test]
    async fn unlock_clears_the_counter_and_the_lock(pool: PgPool) {
        // BR4.
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        sqlx::query(
            "UPDATE admin_accounts SET failed_login_count = 5, locked_until = now() + interval '15 minutes' WHERE id = $1",
        )
        .bind(target)
        .execute(&pool)
        .await
        .unwrap();

        let row = svc.unlock_account(&operator, target, WHY).await.unwrap();

        assert!(!row.locked);
        let failed: i16 = column(
            &pool,
            "SELECT failed_login_count FROM admin_accounts WHERE id = $1",
            target,
        )
        .await;
        assert_eq!(failed, 0);
        assert_eq!(audit_count(&pool, "admin_accounts.account_unlock").await, 1);
        let payload = audit_payload(&pool, "admin_accounts.account_unlock").await;
        assert_eq!(payload["before"]["locked"], true);
        assert_eq!(payload["after"]["locked"], false);
        assert_eq!(payload["before"]["failed_login_count"], 5);
        assert!(payload["before"]["locked_until"].is_string());
        assert_eq!(payload["after"]["failed_login_count"], 0);
        assert!(payload["after"]["locked_until"].is_null());
    }

    #[sqlx::test]
    async fn own_account_is_rejected_on_every_action(pool: PgPool) {
        // AB4, BR5.
        let svc = service(&pool);
        let (operator, seed) = limited_actor(&pool, "ops@example.com", &WRITE).await;
        let me = seed.account_id;
        let (_, other) = limited_actor(&pool, "other@example.com", &[]).await;

        let results = [
            svc.move_account(&operator, (me, 1), other.role_id, WHY)
                .await
                .map(|_| ()),
            svc.suspend_account(&operator, me, WHY).await.map(|_| ()),
            svc.unlock_account(&operator, me, WHY).await.map(|_| ()),
            svc.reset_password(&operator, me, password(), WHY, ip("203.0.113.1"))
                .await
                .map(|_| ()),
            svc.revoke_account_sessions(&operator, me, WHY)
                .await
                .map(|_| ()),
        ];

        for result in results {
            assert!(matches!(result, Err(E::OwnAccount)), "{result:?}");
        }
    }

    /// A limited operator, a second Super Admin that may be touched, and the one the test targets.
    async fn operator_and_super_target(pool: &PgPool) -> (Actor, Uuid, Uuid) {
        let (operator, _) = operator_and_target(pool).await;
        let (_, root) = super_actor(pool, "root@example.com").await;
        let (_, plain) = limited_actor(pool, "plain@example.com", &[]).await;
        (operator, root.account_id, plain.role_id)
    }

    fn assert_super_target_403(result: Result<AccountRow, E>) {
        assert!(
            matches!(&result, Err(E::NotHeld { path, .. }) if *path == "account_id"),
            "{result:?}"
        );
    }

    #[sqlx::test]
    async fn a_limited_actor_cannot_reset_a_super_admin(pool: PgPool) {
        // AB15, BR8.
        let svc = service(&pool);
        let (operator, root, _) = operator_and_super_target(&pool).await;

        let result = svc
            .reset_password(&operator, root, password(), WHY, ip("203.0.113.1"))
            .await;

        assert_super_target_403(result);
        assert_eq!(
            audit_count(&pool, "admin_accounts.account_password_reset").await,
            0
        );
    }

    #[sqlx::test]
    async fn a_limited_actor_cannot_suspend_a_super_admin(pool: PgPool) {
        let svc = service(&pool);
        let (operator, root, _) = operator_and_super_target(&pool).await;

        assert_super_target_403(svc.suspend_account(&operator, root, WHY).await);
    }

    #[sqlx::test]
    async fn a_limited_actor_cannot_unlock_a_super_admin(pool: PgPool) {
        let svc = service(&pool);
        let (operator, root, _) = operator_and_super_target(&pool).await;

        assert_super_target_403(svc.unlock_account(&operator, root, WHY).await);
    }

    #[sqlx::test]
    async fn a_limited_actor_cannot_update_a_super_admin(pool: PgPool) {
        let svc = service(&pool);
        let (operator, root, _) = operator_and_super_target(&pool).await;

        let result = svc
            .update_account(&operator, (root, 1), None, Some("new@example.com"))
            .await;

        assert_super_target_403(result);
    }

    #[sqlx::test]
    async fn a_limited_actor_cannot_revoke_the_sessions_of_a_super_admin(pool: PgPool) {
        let svc = service(&pool);
        let (operator, root, _) = operator_and_super_target(&pool).await;
        seed_session(&pool, root).await;

        let result = svc.revoke_account_sessions(&operator, root, WHY).await;

        assert_super_target_403(result);
        assert_eq!(live_sessions(&pool, root).await, 1);
    }

    #[sqlx::test]
    async fn a_limited_actor_cannot_reactivate_a_super_admin(pool: PgPool) {
        let svc = service(&pool);
        let (operator, root, _) = operator_and_super_target(&pool).await;
        super_actor(&pool, "spare@example.com").await;
        sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
            .bind(root)
            .execute(&pool)
            .await
            .unwrap();

        assert_super_target_403(svc.reactivate_account(&operator, root, WHY).await);
    }

    /// Setting a password or an email takes the target over, so the actor must hold every key of
    /// the target. The same rule covers every action, as it does for a Super Admin.
    #[sqlx::test]
    async fn an_actor_cannot_act_on_an_account_that_holds_a_key_it_lacks(pool: PgPool) {
        let svc = service(&pool);
        let (root, _) = super_actor(&pool, "root@example.com").await;
        let (writer, _) =
            limited_actor(&pool, "w@example.com", &[Permission::AdminAccountsWrite]).await;
        let (_, holder) =
            limited_actor(&pool, "org@example.com", &[Permission::AdminOrgWrite]).await;
        let (_, plain) = limited_actor(&pool, "plain@example.com", &[]).await;
        let id = holder.account_id;

        let results = [
            svc.reset_password(&writer, id, password(), WHY, ip("203.0.113.1"))
                .await,
            svc.update_account(&writer, (id, 1), None, Some("mine@example.com"))
                .await,
            svc.unlock_account(&writer, id, WHY).await,
            svc.move_account(&writer, (id, 1), plain.role_id, WHY).await,
        ];

        for result in results {
            assert!(
                matches!(&result, Err(E::NotHeld { path, keys })
                    if *path == "account_id" && keys == &["admin_org:write"]),
                "{result:?}"
            );
        }
        let allowed = svc
            .reset_password(&root, id, password(), WHY, ip("203.0.113.1"))
            .await;
        assert!(allowed.is_ok(), "{allowed:?}");
    }

    #[sqlx::test]
    async fn a_limited_actor_cannot_move_a_super_admin(pool: PgPool) {
        let svc = service(&pool);
        let (operator, root, plain_role) = operator_and_super_target(&pool).await;

        let result = svc
            .move_account(&operator, (root, 1), plain_role, WHY)
            .await;

        assert_super_target_403(result);
    }

    #[sqlx::test]
    async fn a_role_with_keys_the_actor_lacks_is_403(pool: PgPool) {
        // BR8: create and move.
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        let (_, holder) =
            limited_actor(&pool, "org@example.com", &[Permission::AdminOrgWrite]).await;
        let (writer, _) =
            limited_actor(&pool, "w@example.com", &[Permission::AdminAccountsWrite]).await;

        let create = svc
            .create_account(&writer, "A", "a@example.com", password(), holder.role_id)
            .await;
        let moved = svc
            .move_account(&writer, (target, 1), holder.role_id, WHY)
            .await;
        let allowed = svc
            .move_account(&operator, (target, 1), holder.role_id, WHY)
            .await;

        for result in [create, moved] {
            assert!(
                matches!(&result, Err(E::NotHeld { path, keys })
                    if *path == "role_id" && keys == &["admin_org:write"]),
                "{result:?}"
            );
        }
        assert!(allowed.is_ok(), "{allowed:?}");
    }

    #[sqlx::test]
    async fn a_stale_non_admin_key_on_a_role_does_not_block_assigning_it(pool: PgPool) {
        // S20, BR8: a stored key `admin_from_key` does not resolve is not required.
        let svc = service(&pool);
        let (_, target) = operator_and_target(&pool).await;
        let (_, holder) =
            limited_actor(&pool, "org@example.com", &[Permission::AdminOrgWrite]).await;
        sqlx::query("INSERT INTO admin_role_permissions (role_id, permission_key) VALUES ($1, 'portal_exams:read')")
            .bind(holder.role_id)
            .execute(&pool)
            .await
            .unwrap();
        let (writer, _) = limited_actor(
            &pool,
            "w@example.com",
            &[Permission::AdminAccountsWrite, Permission::AdminOrgWrite],
        )
        .await;

        let moved = svc
            .move_account(&writer, (target, 1), holder.role_id, WHY)
            .await;

        assert!(moved.is_ok(), "{moved:?}");
    }

    #[sqlx::test]
    async fn an_actor_cannot_edit_its_own_name_or_email(pool: PgPool) {
        // BR5 extended.
        let svc = service(&pool);
        let (operator, seed) = limited_actor(&pool, "ops@example.com", &WRITE).await;

        let result = svc
            .update_account(&operator, (seed.account_id, 1), Some("Me"), None)
            .await;

        assert!(matches!(result, Err(E::OwnAccount)), "{result:?}");
    }

    #[sqlx::test]
    async fn an_idle_session_is_not_counted_as_live(pool: PgPool) {
        let svc = service(&pool);
        let (_, target) = operator_and_target(&pool).await;
        seed_session(&pool, target).await;
        assert_eq!(svc.account(target).await.unwrap().live_session_count, 1);

        sqlx::query(
            "UPDATE admin_sessions
                SET created_at = now() - make_interval(secs => $2 + 60),
                    last_seen_at = now() - make_interval(secs => $2)
              WHERE account_id = $1",
        )
        .bind(target)
        .bind((IDLE_SECS + 60) as f64)
        .execute(&pool)
        .await
        .unwrap();

        assert_eq!(svc.account(target).await.unwrap().live_session_count, 0);
    }

    #[sqlx::test]
    async fn the_last_super_admin_cannot_be_suspended_or_moved(pool: PgPool) {
        // AC3, BR6: nothing changes.
        let svc = service(&pool);
        let operator = Actor::system();
        let (_, root) = super_actor(&pool, "root@example.com").await;
        let (_, plain) = limited_actor(&pool, "plain@example.com", &[]).await;

        let suspend = svc
            .suspend_account(&operator, root.account_id, WHY)
            .await
            .unwrap_err();
        let moved = svc
            .move_account(&operator, (root.account_id, 1), plain.role_id, WHY)
            .await
            .unwrap_err();

        assert!(matches!(suspend, E::LastSuperAdmin), "{suspend}");
        assert!(matches!(moved, E::LastSuperAdmin), "{moved}");
        assert_eq!(active_super_admins(&pool).await, 1);
        assert_eq!(
            audit_count(&pool, "admin_accounts.account_suspend").await,
            0
        );
    }

    #[sqlx::test]
    async fn parallel_suspends_keep_one_super_admin(pool: PgPool) {
        // AB3: 20 parallel suspends across two Super Admins.
        let svc = service(&pool);
        let operator = Actor::system();
        let (_, first) = super_actor(&pool, "root1@example.com").await;
        let (_, second) = super_actor(&pool, "root2@example.com").await;

        let results = join_all((0..20).map(|n| {
            let (svc, operator) = (svc.clone(), operator.clone());
            let id = if n % 2 == 0 {
                first.account_id
            } else {
                second.account_id
            };
            async move { svc.suspend_account(&operator, id, WHY).await }
        }))
        .await;

        assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
        for error in results.iter().filter_map(|r| r.as_ref().err()) {
            assert!(
                matches!(error, E::LastSuperAdmin | E::InvalidState(_)),
                "{error}"
            );
        }
        assert_eq!(active_super_admins(&pool).await, 1);
    }

    #[sqlx::test]
    async fn parallel_suspend_and_move_keep_one_super_admin(pool: PgPool) {
        // T07, AB3: a suspend of one Super Admin against a move of the other off the system Role.
        let svc = service(&pool);
        let operator = Actor::system();
        let (_, first) = super_actor(&pool, "root1@example.com").await;
        let (_, second) = super_actor(&pool, "root2@example.com").await;
        let (_, plain) = limited_actor(&pool, "plain@example.com", &[]).await;

        let (suspended, moved) = tokio::join!(
            svc.suspend_account(&operator, first.account_id, WHY),
            svc.move_account(&operator, (second.account_id, 1), plain.role_id, WHY),
        );

        assert!(suspended.is_ok() ^ moved.is_ok(), "{suspended:?} {moved:?}");
        assert_eq!(active_super_admins(&pool).await, 1);
    }

    #[sqlx::test]
    async fn a_reset_sets_a_new_hash_the_flag_and_ends_sessions(pool: PgPool) {
        // BR3.
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        seed_session(&pool, target).await;
        sqlx::query("UPDATE admin_accounts SET failed_login_count = 3, locked_until = now() + interval '1 hour' WHERE id = $1")
            .bind(target)
            .execute(&pool)
            .await
            .unwrap();
        let before: String = column(
            &pool,
            "SELECT password_hash FROM admin_accounts WHERE id = $1",
            target,
        )
        .await;

        let row = svc
            .reset_password(&operator, target, password(), WHY, ip("203.0.113.1"))
            .await
            .unwrap();

        let after: String = column(
            &pool,
            "SELECT password_hash FROM admin_accounts WHERE id = $1",
            target,
        )
        .await;
        assert_ne!(before, after);
        assert!(row.password_reset_required && !row.locked);
        assert_eq!(live_sessions(&pool, target).await, 0);
        assert_eq!(
            audit_count(&pool, "admin_accounts.account_password_reset").await,
            1
        );
        let payload = audit_payload(&pool, "admin_accounts.account_password_reset").await;
        assert_eq!(payload["before"]["locked"], true);
        assert_eq!(payload["before"]["password_reset_required"], false);
        assert_eq!(payload["before"]["live_sessions"], 1);
        assert_eq!(payload["after"]["password_reset_required"], true);
        assert_eq!(payload["before"]["failed_login_count"], 3);
        assert!(payload["before"]["locked_until"].is_string());
        assert_eq!(payload["after"]["failed_login_count"], 0);
        assert!(payload["after"]["locked_until"].is_null());
        assert!(!payload["before"].to_string().contains("argon2"));
    }

    #[sqlx::test]
    async fn resetting_the_last_super_admin_is_409_and_changes_nothing(pool: PgPool) {
        // BR6: hash, sessions, and flag stay.
        let svc = service(&pool);
        let operator = Actor::system();
        let (_, root) = super_actor(&pool, "root@example.com").await;
        seed_session(&pool, root.account_id).await;
        let before: String = column(
            &pool,
            "SELECT password_hash FROM admin_accounts WHERE id = $1",
            root.account_id,
        )
        .await;

        let error = svc
            .reset_password(
                &operator,
                root.account_id,
                password(),
                WHY,
                ip("203.0.113.1"),
            )
            .await
            .unwrap_err();

        assert!(matches!(error, E::LastSuperAdmin), "{error}");
        let after: String = column(
            &pool,
            "SELECT password_hash FROM admin_accounts WHERE id = $1",
            root.account_id,
        )
        .await;
        let flag: bool = column(
            &pool,
            "SELECT password_reset_required FROM admin_accounts WHERE id = $1",
            root.account_id,
        )
        .await;
        assert_eq!(before, after);
        assert!(!flag);
        assert_eq!(live_sessions(&pool, root.account_id).await, 1);
    }

    #[sqlx::test]
    async fn create_and_reset_write_no_secret(pool: PgPool) {
        // AB11, S03.
        let svc = service(&pool);
        keep_a_super_admin(&pool).await;
        let (operator, seed) = limited_actor(&pool, "ops@example.com", &WRITE).await;
        let created = svc
            .create_account(&operator, "A", "a@example.com", password(), seed.role_id)
            .await
            .unwrap();
        svc.reset_password(&operator, created.id, password(), WHY, ip("203.0.113.1"))
            .await
            .unwrap();

        let leaks: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM audit_logs WHERE payload::text LIKE '%' || $1 || '%' OR payload::text LIKE '%argon2%'",
        )
        .bind(PASSWORD)
        .fetch_one(&pool)
        .await
        .unwrap();

        assert_eq!(leaks, 0);
    }

    #[sqlx::test]
    async fn revoking_sessions_ends_them_and_audits(pool: PgPool) {
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        seed_session(&pool, target).await;
        seed_session(&pool, target).await;

        svc.revoke_account_sessions(&operator, target, WHY)
            .await
            .unwrap();

        assert_eq!(live_sessions(&pool, target).await, 0);
        let payload = audit_payload(&pool, "admin_accounts.account_sessions_revoke").await;
        assert_eq!(payload["before"]["live_sessions"], 2);
        assert_eq!(payload["after"]["revoked_sessions"], 2);
    }

    #[sqlx::test]
    async fn the_eleventh_reset_in_an_hour_is_429(pool: PgPool) {
        // AB13, BR14: 10 per actor.
        let svc = service(&pool);
        let (operator, target) = operator_and_target(&pool).await;
        for n in 0..10 {
            let address = format!("203.0.113.{n}");
            svc.reset_password(&operator, target, password(), WHY, ip(&address))
                .await
                .unwrap();
        }

        let eleventh = svc
            .reset_password(&operator, target, password(), WHY, ip("203.0.113.99"))
            .await
            .unwrap_err();

        assert!(
            matches!(eleventh, E::RateLimited { retry_after_secs } if retry_after_secs > 0),
            "{eleventh}"
        );
        assert_eq!(
            audit_count(&pool, "admin_accounts.account_password_reset").await,
            10
        );
    }

    #[sqlx::test]
    async fn a_redis_failure_is_503_and_resets_nothing(pool: PgPool) {
        // AB13, N5.
        let svc = service_with_store(&pool, Arc::new(BrokenStore));
        let (operator, target) = operator_and_target(&pool).await;
        let before: String = column(
            &pool,
            "SELECT password_hash FROM admin_accounts WHERE id = $1",
            target,
        )
        .await;

        let error = svc
            .reset_password(&operator, target, password(), WHY, ip("203.0.113.1"))
            .await
            .unwrap_err();

        assert!(matches!(error, E::LimitStoreUnavailable), "{error}");
        let after: String = column(
            &pool,
            "SELECT password_hash FROM admin_accounts WHERE id = $1",
            target,
        )
        .await;
        assert_eq!(before, after);
    }

    /// Four operators rotate so no actor passes its own limit of 10.
    async fn operators(pool: &PgPool) -> Vec<Actor> {
        keep_a_super_admin(pool).await;
        let mut list = Vec::new();
        for n in 0..4 {
            list.push(
                limited_actor(pool, &format!("ops{n}@example.com"), &WRITE)
                    .await
                    .0,
            );
        }
        list
    }

    #[sqlx::test]
    async fn the_thirty_first_reset_from_one_ip_is_429(pool: PgPool) {
        // BR14: 30 per client IP.
        let svc = service(&pool);
        let operators = operators(&pool).await;
        let target = seed_account(&pool, "target@example.com", &[], false)
            .await
            .account_id;
        for n in 0..30 {
            svc.reset_password(
                &operators[n % 4],
                target,
                password(),
                WHY,
                ip("203.0.113.7"),
            )
            .await
            .unwrap();
        }

        let error = svc
            .reset_password(&operators[0], target, password(), WHY, ip("203.0.113.7"))
            .await
            .unwrap_err();

        assert!(matches!(error, E::RateLimited { .. }), "{error}");
    }

    #[sqlx::test]
    async fn two_ipv6_addresses_of_one_slash_64_share_the_bucket(pool: PgPool) {
        let svc = service(&pool);
        let operators = operators(&pool).await;
        let target = seed_account(&pool, "target@example.com", &[], false)
            .await
            .account_id;
        for n in 0..30 {
            let address = if n % 2 == 0 {
                "2001:db8:0:1::1"
            } else {
                "2001:db8:0:1::2"
            };
            svc.reset_password(&operators[n % 4], target, password(), WHY, ip(address))
                .await
                .unwrap();
        }

        let error = svc
            .reset_password(
                &operators[0],
                target,
                password(),
                WHY,
                ip("2001:db8:0:1::ffff"),
            )
            .await
            .unwrap_err();

        assert!(matches!(error, E::RateLimited { .. }), "{error}");
    }

    #[sqlx::test]
    async fn a_rejected_own_account_attempt_still_counts(pool: PgPool) {
        // BR14: the counter counts attempts.
        let svc = service(&pool);
        let (operator, seed) = limited_actor(&pool, "ops@example.com", &WRITE).await;
        let (_, other) = limited_actor(&pool, "other@example.com", &[]).await;
        for n in 0..10 {
            let address = format!("203.0.113.{n}");
            let own = svc
                .reset_password(&operator, seed.account_id, password(), WHY, ip(&address))
                .await
                .unwrap_err();
            assert!(matches!(own, E::OwnAccount), "{own}");
        }

        let next = svc
            .reset_password(
                &operator,
                other.account_id,
                password(),
                WHY,
                ip("203.0.113.99"),
            )
            .await
            .unwrap_err();

        assert!(matches!(next, E::RateLimited { .. }), "{next}");
    }

    #[sqlx::test]
    async fn an_unknown_account_is_not_found_and_a_list_is_one_page(pool: PgPool) {
        let svc = service(&pool);
        let (operator, _) = operator_and_target(&pool).await;

        let missing = svc
            .suspend_account(&operator, Uuid::now_v7(), WHY)
            .await
            .unwrap_err();
        let page = svc
            .list_accounts(
                &AccountFilter::default(),
                platform::pagination::Sort {
                    key: crate::modules::admin::accounts::model::AccountSortKey::Name,
                    dir: platform::pagination::SortDir::Asc,
                },
                None,
                1,
            )
            .await
            .unwrap();

        assert!(matches!(missing, E::NotFound("account")), "{missing}");
        assert_eq!(page.items.len(), 1);
        assert!(page.next_cursor.is_some());
    }

    // ---- Hybrid search of the Accounts list (ADR 0011, T5) ----

    fn by(key: AccountSortKey, dir: SortDir) -> Sort<AccountSortKey> {
        Sort { key, dir }
    }

    /// Page inputs with a search window of `window` rows (ADR 0011, BR3).
    fn page_of(
        sort: Sort<AccountSortKey>,
        cursor: Option<&Cursor>,
        limit: u16,
        window: i64,
    ) -> repository::ListPage<'_> {
        repository::ListPage {
            sort,
            cursor,
            limit,
            idle_secs: IDLE_SECS,
            window,
        }
    }

    fn search(q: &str) -> AccountFilter {
        AccountFilter {
            q: Some(q.to_owned()),
            ..AccountFilter::default()
        }
    }

    /// 40 Accounts: names `Admin 0..5` (duplicates) for 32 of them and `Zed 0..2` for the other 8;
    /// every email holds `mail`; every third Account is suspended; `created_at` has 4 duplicate
    /// values; every even Account holds one shared Role. Returns that Role.
    async fn seed_search_fixture(pool: &PgPool) -> Uuid {
        keep_a_super_admin(pool).await; // BR6: the deferred guard needs one Super Admin
        let mut shared = None;
        for n in 0..40 {
            let name = if n < 32 {
                format!("Admin {}", n % 6)
            } else {
                format!("Zed {}", n % 3)
            };
            let seed = seed_account(pool, &format!("u{n:02}@mail.example.com"), &[], false).await;
            let role = if n % 2 == 0 {
                *shared.get_or_insert(seed.role_id)
            } else {
                seed.role_id
            };
            sqlx::query(
                "UPDATE admin_accounts
                    SET name = $2, role_id = $3,
                        created_at = '2026-01-01T00:00:00Z'::timestamptz + make_interval(hours => $4)
                  WHERE id = $1",
            )
            .bind(seed.account_id)
            .bind(name)
            .bind(role)
            .bind(n % 4)
            .execute(pool)
            .await
            .unwrap();
            if n % 3 == 0 {
                sqlx::query("UPDATE admin_accounts SET status = 'suspended' WHERE id = $1")
                    .bind(seed.account_id)
                    .execute(pool)
                    .await
                    .unwrap();
            }
        }
        shared.unwrap()
    }

    /// One page through the repository on a pinned connection, with the statements it ran (T09).
    /// The caller warms the path up first.
    async fn measured_page(
        conn: &mut PgConnection,
        filter: &AccountFilter,
        page: repository::ListPage<'_>,
    ) -> (CursorPage<AccountRow>, usize) {
        let (sort, limit) = (page.sort, page.limit);
        let (rows, statements) = count_queries(repository::list_accounts(conn, filter, page)).await;
        let page = CursorPage::from_rows(rows.unwrap(), limit, sort, |row| {
            (account_value(sort.key, row), row.id)
        })
        .unwrap();
        (page, statements)
    }

    /// Every id of a filtered list, read page by page, one list read per page.
    async fn walk_ids(
        pool: &PgPool,
        filter: &AccountFilter,
        sort: Sort<AccountSortKey>,
        limit: u16,
        window: i64,
    ) -> Vec<Uuid> {
        let mut ids = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut tx = begin_list_read(pool).await.unwrap();
            let decoded = cursor
                .as_deref()
                .map(|raw| Cursor::decode(raw, sort).unwrap());
            let page = page_of(sort, decoded.as_ref(), limit, window);
            let (page, _) = measured_page(&mut tx, filter, page).await;
            tx.commit().await.unwrap();
            ids.extend(page.items.iter().map(|row| row.id));
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }
        ids
    }

    /// The reference of BR8: a plain filtered and sorted read, with no window and no trigram read.
    async fn reference_ids(
        pool: &PgPool,
        q: &str,
        filter: &AccountFilter,
        sort: Sort<AccountSortKey>,
    ) -> Vec<Uuid> {
        let pattern = escape_like(q);
        let mut qb = QueryBuilder::<Postgres>::new("SELECT id FROM admin_accounts WHERE TRUE");
        qb.push(" AND (name ILIKE '%' || ")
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
        sort.push_order(&mut qb);
        qb.build_query_scalar::<Uuid>()
            .fetch_all(pool)
            .await
            .unwrap()
    }

    #[sqlx::test]
    async fn hybrid_pages_equal_a_plain_read_in_both_directions(pool: PgPool) {
        // AC8, BR8: window 7 and limit 5 reach both steps; duplicates in name and created_at.
        let shared = seed_search_fixture(&pool).await;
        let statuses = [
            None,
            Some(AccountStatus::Active),
            Some(AccountStatus::Suspended),
        ];
        let roles = [None, Some(shared)];
        for q in ["mail", "zed", "admin 1", "xyzq"] {
            for key in [
                AccountSortKey::Name,
                AccountSortKey::Email,
                AccountSortKey::CreatedAt,
            ] {
                for dir in [SortDir::Asc, SortDir::Desc] {
                    for status in statuses {
                        for role_id in roles {
                            let filter = AccountFilter {
                                q: Some(q.to_owned()),
                                status,
                                role_id,
                            };
                            let sort = by(key, dir);

                            let walked = walk_ids(&pool, &filter, sort, 5, 7).await;

                            let expected = reference_ids(&pool, q, &filter, sort).await;
                            assert_eq!(walked, expected, "q {q:?} {key:?} {dir:?} {status:?}");
                        }
                    }
                }
            }
        }
    }

    #[sqlx::test]
    async fn account_search_runs_one_or_two_statements_for_any_limit(pool: PgPool) {
        // ADR 0011, N4, T09: no `q` and a dense term are one statement; a term with no match in
        // the window is two. The count never depends on the rows (D09).
        seed_search_fixture(&pool).await;
        let mut tx = begin_list_read(&pool).await.unwrap();
        let sort = by(AccountSortKey::Name, SortDir::Asc);
        let plain = AccountFilter::default();
        let dense = search("mail");
        let none = search("xyzq");

        for (filter, expected) in [(&plain, 1), (&dense, 1), (&none, 2)] {
            measured_page(&mut tx, filter, page_of(sort, None, 20, 30)).await; // warm up
            for limit in [1, 20] {
                let (page, statements) =
                    measured_page(&mut tx, filter, page_of(sort, None, limit, 30)).await;
                assert_eq!(statements, expected, "q {:?} limit {limit}", filter.q);
                assert!(page.items.len() <= usize::from(limit));
            }
        }
    }

    #[sqlx::test]
    async fn account_plans_use_the_sort_index_and_the_trigram_indexes(pool: PgPool) {
        // AC4, AC4b: plan shape on a generic plan (N3). Index names only, never costs (T12).
        seed_search_fixture(&pool).await;
        let keys = [
            (AccountSortKey::Name, "admin_accounts_name_id_idx"),
            (AccountSortKey::Email, "admin_accounts_email_uq"),
            (AccountSortKey::CreatedAt, "admin_accounts_created_id_idx"),
        ];
        let none = AccountFilter::default();
        for (key, sort_index) in keys {
            let sort = by(key, SortDir::Asc);
            let page = page_of(sort, None, 20, SEARCH_WINDOW);

            let window = repository::account_window_query("xyzq", &none, page);
            assert_plan(&pool, "window", window.sql().as_str(), &[sort_index]).await;

            let trigram = repository::account_trigram_query("xyzq", &none, page);
            assert_plan(
                &pool,
                "trigram",
                trigram.sql().as_str(),
                &[
                    "admin_accounts_name_trgm_idx",
                    "admin_accounts_email_trgm_idx",
                ],
            )
            .await;

            let plain = repository::account_plain_query(&none, page);
            assert_plan(&pool, "plain", plain.sql().as_str(), &[sort_index]).await;
        }
    }
}
