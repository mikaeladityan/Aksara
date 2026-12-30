//! What an operator does to the sign-in of another `Account`: unlock, password reset, MFA reset,
//! end the sessions (BR3 to BR5, BR14, admin-auth BR31).

use std::{net::IpAddr, time::Duration};

use secrecy::SecretString;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{
    AdminAccountsService, accounts::status_name, record, reject_own_account, require_row, trimmed,
};
use crate::{
    modules::admin::{
        accounts::{error::AdminAccountsError, model::AccountRow, repository},
        auth::{AdminAuthService, IDLE_SECS},
    },
    permission::Actor,
};
use platform::rate_limit::{RateLimit, ip_bucket};

/// Password resets per actor and per client IP, each in a window of one hour (N5, BR14).
const RESET_ACTOR_LIMIT: u32 = 10;
const RESET_IP_LIMIT: u32 = 30;
const RESET_WINDOW: Duration = Duration::from_secs(3600);
const RESET_ACTOR_SCOPE: &str = "admin_accounts.reset.actor";
const RESET_IP_SCOPE: &str = "admin_accounts.reset.ip";
const UNKNOWN_IP_BUCKET: &str = "unknown";

/// Fields of `POST /admin/accounts/{id}/password-reset`, and the client IP of the request (BR14).
pub(in crate::modules::admin::accounts) struct ResetPassword<'a> {
    pub password: SecretString,
    pub reason: &'a str,
    pub ip: Option<IpAddr>,
}

impl AdminAccountsService {
    /// The non-sensitive state of a locked `Account` for the audit `before` object (S03, S14).
    /// It holds no password and no hash.
    pub(super) async fn state_before(
        tx: &mut PgConnection,
        id: Uuid,
    ) -> Result<serde_json::Value, AdminAccountsError> {
        let row = require_row(repository::find_account(tx, id, IDLE_SECS).await?)?;
        Ok(json!({
            "status": status_name(row.status),
            "locked": row.locked,
            "password_reset_required": row.password_reset_required,
            "live_sessions": row.live_session_count,
            "mfa_enrolled": row.mfa_enrolled,
        }))
    }

    /// `state_before` plus the failure counter and the lock end, for the actions that clear
    /// both (S14, N4). They are counters: no secret.
    async fn state_before_with_failures(
        tx: &mut PgConnection,
        id: Uuid,
    ) -> Result<serde_json::Value, AdminAccountsError> {
        let mut before = Self::state_before(tx, id).await?;
        let (failed_login_count, locked_until) = repository::find_login_failures(tx, id)
            .await?
            .ok_or(AdminAccountsError::NotFound("account"))?;
        if let Some(fields) = before.as_object_mut() {
            fields.insert("failed_login_count".to_owned(), json!(failed_login_count));
            fields.insert("locked_until".to_owned(), json!(locked_until));
        }
        Ok(before)
    }

    /// Clears the failure counter and the lock (BR4, BR5).
    pub(in crate::modules::admin::accounts) async fn unlock_account(
        &self,
        actor: &Actor,
        id: Uuid,
        reason: &str,
    ) -> Result<AccountRow, AdminAccountsError> {
        reject_own_account(actor, id)?;
        let reason = trimmed(reason, "reason")?;
        let mut tx = self.db.begin().await?;
        Self::lock_account_for(&mut tx, actor, id).await?;
        let before = Self::state_before_with_failures(&mut tx, id).await?;
        repository::unlock_account(&mut tx, id).await?;
        let payload = json!({
            "reason": reason,
            "before": before,
            "after": { "locked": false, "failed_login_count": 0, "locked_until": null },
        });
        record(&mut tx, actor, "admin_accounts.account_unlock", id, payload).await?;
        let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
        tx.commit().await?;
        require_row(row)
    }

    /// Counts one reset attempt for the actor and for the client IP (N5, BR14). A rejected
    /// attempt counts too. A Redis failure is 503 before any write.
    async fn count_reset_attempt(
        &self,
        actor: &Actor,
        ip: Option<IpAddr>,
    ) -> Result<(), AdminAccountsError> {
        let actor_id = actor.user_id().to_string();
        let bucket = ip.map_or_else(|| UNKNOWN_IP_BUCKET.to_owned(), ip_bucket);
        let checks = [
            (RESET_ACTOR_SCOPE, actor_id, RESET_ACTOR_LIMIT),
            (RESET_IP_SCOPE, bucket, RESET_IP_LIMIT),
        ];
        for (scope, id, limit) in checks {
            match self.limiter.hit(scope, &id, limit, RESET_WINDOW).await? {
                RateLimit::Allowed => {}
                RateLimit::Blocked { retry_after_secs } => {
                    return Err(AdminAccountsError::RateLimited { retry_after_secs });
                }
            }
        }
        Ok(())
    }

    /// Operator password reset (BR3, BR5, BR6, BR14): temporary password, flag, no lock, no
    /// session. The last Super Admin cannot be reset (409, nothing changes).
    pub(in crate::modules::admin::accounts) async fn reset_password_with(
        &self,
        actor: &Actor,
        id: Uuid,
        input: ResetPassword<'_>,
    ) -> Result<AccountRow, AdminAccountsError> {
        let ResetPassword {
            password,
            reason,
            ip,
        } = input;
        self.count_reset_attempt(actor, ip).await?;
        reject_own_account(actor, id)?;
        let reason = trimmed(reason, "reason")?;
        let target = self.account(id).await?;
        let hash = AdminAuthService::hash_password(password, &target.email, &target.name).await?;
        let mut tx = self.db.begin().await?;
        repository::lock_super_admins(&mut tx).await?;
        Self::lock_account_for(&mut tx, actor, id).await?;
        let before = Self::state_before_with_failures(&mut tx, id).await?;
        repository::reset_account_password(&mut tx, id, &hash).await?;
        Self::require_a_super_admin(&mut tx).await?;
        let revoked = AdminAuthService::revoke_all_sessions(&mut tx, id).await?;
        let payload = json!({
            "reason": reason,
            "before": before,
            "after": {
                "password_reset_required": true,
                "revoked_sessions": revoked,
                "failed_login_count": 0,
                "locked_until": null,
            },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.account_password_reset",
            id,
            payload,
        )
        .await?;
        let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
        tx.commit().await?;
        require_row(row)
    }

    /// Removes the MFA of an Account that lost its phone, and ends its sessions (admin-auth BR31).
    /// The next sign-in enrolls again.
    pub(in crate::modules::admin::accounts) async fn reset_account_mfa(
        &self,
        actor: &Actor,
        id: Uuid,
        reason: &str,
    ) -> Result<AccountRow, AdminAccountsError> {
        reject_own_account(actor, id)?;
        let reason = trimmed(reason, "reason")?;
        let mut tx = self.db.begin().await?;
        Self::lock_account_for(&mut tx, actor, id).await?;
        let before = Self::state_before(&mut tx, id).await?;
        if !AdminAuthService::remove_mfa(&mut tx, id).await? {
            return Err(AdminAccountsError::InvalidState("the Account has no MFA"));
        }
        let revoked = AdminAuthService::revoke_all_sessions(&mut tx, id).await?;
        let payload = json!({
            "reason": reason,
            "before": before,
            "after": { "mfa_enrolled": false, "revoked_sessions": revoked },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.account_mfa_reset",
            id,
            payload,
        )
        .await?;
        let row = repository::find_account(&mut *tx, id, IDLE_SECS).await?;
        tx.commit().await?;
        require_row(row)
    }

    /// Ends every live session of an Account (BR5).
    pub(in crate::modules::admin::accounts) async fn revoke_account_sessions(
        &self,
        actor: &Actor,
        id: Uuid,
        reason: &str,
    ) -> Result<AccountRow, AdminAccountsError> {
        reject_own_account(actor, id)?;
        let reason = trimmed(reason, "reason")?;
        let mut tx = self.db.begin().await?;
        Self::lock_account_for(&mut tx, actor, id).await?;
        let before = Self::state_before(&mut tx, id).await?;
        let revoked = AdminAuthService::revoke_all_sessions(&mut tx, id).await?;
        let payload = json!({
            "reason": reason,
            "before": before,
            "after": { "revoked_sessions": revoked },
        });
        record(
            &mut tx,
            actor,
            "admin_accounts.account_sessions_revoke",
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
    use sqlx::PgPool;

    use super::AdminAccountsError as E;
    use crate::{
        modules::admin::{
            accounts::service::test_support::{
                audit_count, audit_payload, limited_actor, service, super_actor,
            },
            auth::test_support::{enroll, seed_session},
        },
        permission::Permission,
    };
    use platform::test_support::{count_queries, one_connection_pool};

    const WHY: &str = "lost phone";

    #[sqlx::test]
    async fn an_mfa_reset_needs_a_reason_ends_sessions_and_refuses_the_own_account(pool: PgPool) {
        // BR31, BR5
        let svc = service(&pool);
        let (root, own) = super_actor(&pool, "root@example.com").await;
        let (_, target) = limited_actor(&pool, "a@example.com", &[]).await;
        for account in [own.account_id, target.account_id] {
            enroll(&pool, account).await;
            seed_session(&pool, account).await;
        }

        let blank = svc.reset_account_mfa(&root, target.account_id, "  ").await;
        let mine = svc.reset_account_mfa(&root, own.account_id, WHY).await;
        let row = svc
            .reset_account_mfa(&root, target.account_id, WHY)
            .await
            .unwrap();
        let again = svc.reset_account_mfa(&root, target.account_id, WHY).await;

        assert!(matches!(blank, Err(E::Invalid { .. })), "{blank:?}");
        assert!(matches!(mine, Err(E::OwnAccount)), "{mine:?}");
        assert!(matches!(again, Err(E::InvalidState(_))), "{again:?}");
        assert!(!row.mfa_enrolled);
        assert_eq!(row.live_session_count, 0);
        assert_eq!(
            audit_count(&pool, "admin_accounts.account_mfa_reset").await,
            1
        );
        let payload = audit_payload(&pool, "admin_accounts.account_mfa_reset").await;
        assert_eq!(payload["reason"], WHY);
        assert_eq!(payload["before"]["mfa_enrolled"], true);
        assert_eq!(payload["before"]["live_sessions"], 1);
        assert_eq!(payload["after"]["mfa_enrolled"], false);
        assert_eq!(payload["after"]["revoked_sessions"], 1);
    }

    #[sqlx::test]
    async fn only_a_super_admin_resets_the_mfa_of_a_super_admin(pool: PgPool) {
        // BR31, BR8, AB15
        let svc = service(&pool);
        let (root, target) = super_actor(&pool, "root@example.com").await;
        let (other_root, _) = super_actor(&pool, "other@example.com").await;
        let (operator, _) = limited_actor(
            &pool,
            "op@example.com",
            &[
                Permission::AdminAccountsRead,
                Permission::AdminAccountsWrite,
            ],
        )
        .await;
        enroll(&pool, target.account_id).await;
        drop(root);

        let refused = svc
            .reset_account_mfa(&operator, target.account_id, WHY)
            .await;
        let allowed = svc
            .reset_account_mfa(&other_root, target.account_id, WHY)
            .await;

        assert!(
            matches!(&refused, Err(E::NotHeld { path, .. }) if *path == "account_id"),
            "{refused:?}"
        );
        assert!(allowed.is_ok(), "{allowed:?}");
    }

    #[sqlx::test]
    async fn an_mfa_reset_costs_the_same_statements_for_any_number_of_sessions(pool: PgPool) {
        // T09. One warmed connection: a cold one adds enum type lookups.
        let one = one_connection_pool(&pool).await;
        let svc = service(&one);
        let (root, _) = super_actor(&pool, "root@example.com").await;
        let mut counts = Vec::new();
        for (email, sessions) in [
            ("warm@example.com", 0),
            ("one@example.com", 1),
            ("ten@example.com", 10),
        ] {
            let (_, target) = limited_actor(&pool, email, &[]).await;
            enroll(&pool, target.account_id).await;
            for _ in 0..sessions {
                seed_session(&pool, target.account_id).await;
            }
            let (row, statements) =
                count_queries(svc.reset_account_mfa(&root, target.account_id, WHY)).await;
            assert!(row.is_ok(), "{row:?}");
            counts.push(statements);
        }
        assert_eq!(counts[1], counts[2], "{counts:?}");
    }
}
