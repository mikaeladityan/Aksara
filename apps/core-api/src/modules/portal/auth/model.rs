//! Row types read from the Portal tables. Never returned to a client (H04); `dto.rs` maps them.

use sqlx::types::time::OffsetDateTime;
use uuid::Uuid;

/// Everything the sign-in and the password change need from an account.
#[derive(Clone)]
pub(super) struct AccountAuth {
    pub id: Uuid,
    /// `None` for an account that came from Google and never set a password.
    pub password_hash: Option<String>,
    /// The credential revision. A rehash keeps it; only a password change moves it.
    pub password_changed_at: Option<OffsetDateTime>,
    /// `locked_until > now()` according to the database clock.
    pub locked: bool,
    /// Seconds until the lock ends. Zero when not locked.
    pub lock_remaining_secs: i64,
}

/// Result of counting one wrong password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FailureOutcome {
    /// This failure reached the threshold and locked the account.
    pub locked_now: bool,
    pub lock_remaining_secs: i64,
}

/// The session and the account that the hot query loads on every request.
#[derive(Debug, Clone)]
pub(super) struct SessionContext {
    pub session_id: Uuid,
    pub account_id: Uuid,
    pub name: String,
    pub email: String,
    pub has_password: bool,
    pub google_linked: bool,
    /// The Lembaga of the session (BR15). Unchecked: each tenant route reads the membership again.
    pub active_tenant_id: Option<Uuid>,
    /// The session was last seen more than a minute ago; the caller may `touch_session`.
    pub needs_touch: bool,
}

/// A stored session, for the list and for the answer of a sign-in.
#[derive(Debug, Clone)]
pub(super) struct SessionRow {
    pub id: Uuid,
    pub ip: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: OffsetDateTime,
    pub last_seen_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

/// Values for a new session. `absolute_secs` is the absolute lifetime (BR9).
#[derive(Debug, Clone)]
pub(super) struct NewSession<'a> {
    pub id: Uuid,
    pub account_id: Uuid,
    pub ip: Option<&'a str>,
    pub user_agent: Option<&'a str>,
    pub absolute_secs: i64,
}

/// An open registration behind a live link.
#[derive(Clone)]
pub(super) struct OpenRegistration {
    pub name: String,
    pub email: String,
}

/// What a link mail needs: the address and the life of its link.
#[derive(Clone)]
pub(super) struct LinkMail {
    pub email: String,
    pub requested_at: OffsetDateTime,
    pub expires_at: OffsetDateTime,
}

/// The account behind a live reset link.
#[derive(Clone)]
pub(super) struct OpenReset {
    pub account_id: Uuid,
    pub email: String,
    pub name: String,
}
