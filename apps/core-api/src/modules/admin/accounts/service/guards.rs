//! The checks that a change of an Account runs: BR6 and BR8.

use sqlx::PgConnection;

use super::AdminAccountsService;
use crate::{
    modules::admin::accounts::{error::AdminAccountsError, repository},
    permission::Actor,
};

impl AdminAccountsService {
    /// BR8, OR8: only an Account on a system Role may do this.
    pub(super) async fn require_super_actor(
        conn: &mut PgConnection,
        actor: &Actor,
    ) -> Result<(), AdminAccountsError> {
        Self::require_super_actor_at(conn, actor, "all_permissions").await
    }

    /// Same check with the `path` of the 403 detail row (`account_id` for AB15).
    pub(super) async fn require_super_actor_at(
        conn: &mut PgConnection,
        actor: &Actor,
        path: &'static str,
    ) -> Result<(), AdminAccountsError> {
        if actor.is_system() || repository::holds_all_permissions(conn, actor.user_id()).await? {
            return Ok(());
        }
        Err(AdminAccountsError::NotHeld {
            path,
            keys: vec!["all_permissions".to_owned()],
        })
    }

    /// BR6 after the write, inside the lock: at least one Super Admin must remain.
    pub(super) async fn require_a_super_admin(
        tx: &mut PgConnection,
    ) -> Result<(), AdminAccountsError> {
        if repository::count_super_admins(tx).await? == 0 {
            return Err(AdminAccountsError::LastSuperAdmin);
        }
        Ok(())
    }
}
