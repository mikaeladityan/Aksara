//! Row types read from the admin tables. Never returned to a client (H04); `dto.rs` maps them.

use sqlx::types::time::OffsetDateTime;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "admin_account_status", rename_all = "snake_case")]
pub(crate) enum AccountStatus {
    Active,
    Suspended,
}

/// Everything the login and the password change need from an `Account`.
#[derive(Debug, Clone)]
pub(super) struct AccountAuth {
    pub id: Uuid,
    pub status: AccountStatus,
    pub password_hash: String,
    /// The credential revision. A rehash keeps it; only a password change moves it (BR2, BR8).
    pub password_changed_at: OffsetDateTime,
    /// `locked_until > now()` according to the database clock.
    pub locked: bool,
    /// Seconds until the lock ends. Zero when not locked.
    pub lock_remaining_secs: i64,
}

/// Result of counting one failed password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FailureOutcome {
    /// This failure reached the threshold and locked the `Account`.
    pub locked_now: bool,
    pub lock_remaining_secs: i64,
}

/// The session and the caller that the hot query loads on every request (N3 of the plan).
#[derive(Debug, Clone)]
pub(super) struct SessionContext {
    pub session_id: Uuid,
    pub account_id: Uuid,
    pub name: String,
    pub email: String,
    pub division_id: Uuid,
    pub division_name: String,
    pub position_id: Uuid,
    pub position_name: String,
    /// `None` for a system Position.
    pub position_rank: Option<i32>,
    pub role_id: Uuid,
    /// The Position is a system Position: every key.
    pub all_permissions: bool,
    /// An operator set the password; only the password change is open (BR2 of admin-accounts).
    pub password_reset_required: bool,
    /// A confirmed second factor exists. Without it only the enrollment is open (BR26).
    pub mfa_enrolled: bool,
    /// Raw keys of the Role. Unknown keys stay here and are ignored when mapped to
    /// `Permission`.
    pub permission_keys: Vec<String>,
    /// The session was last seen more than a minute ago; the caller may `touch_session`.
    pub needs_touch: bool,
}

/// A stored session, for the list and for the response of a login.
#[derive(Debug, Clone)]
pub(super) struct SessionRow {
    pub id: Uuid,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: OffsetDateTime,
    pub last_seen_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

/// Values for a new session. `absolute_secs` is the absolute lifetime (BR6).
#[derive(Debug, Clone)]
pub(super) struct NewSession<'a> {
    pub id: Uuid,
    pub account_id: Uuid,
    pub ip: Option<&'a str>,
    pub user_agent: Option<&'a str>,
    pub absolute_secs: i64,
}

/// Values for a new `Account`.
#[derive(Debug, Clone)]
pub(super) struct NewAccount<'a> {
    pub id: Uuid,
    pub role_id: Uuid,
    pub email: &'a str,
    pub name: &'a str,
    pub password_hash: &'a str,
}
