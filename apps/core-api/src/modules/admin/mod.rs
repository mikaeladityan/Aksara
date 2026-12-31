//! Internal Admin features. One folder per feature below this one.

pub(crate) mod accounts;
pub(crate) mod auth;

/// The one advisory lock key of every BR6 mutation (N1). The trigger function
/// `admin_super_admin_guard` writes the same literal.
const ADMIN_SUPER_ADMIN_LOCK_KEY: i64 = 7_243_051_900_001;
