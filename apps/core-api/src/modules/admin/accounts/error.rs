use axum::http::StatusCode;

use super::repository::{is_last_super_admin, is_system_record};
use platform::{
    auth::PasswordError,
    db,
    error::{AppError, FieldError},
    pagination::PageError,
    rate_limit::RateLimitUnavailable,
};

#[derive(Debug, thiserror::Error)]
pub(super) enum AdminAccountsError {
    #[error("{0} not found")]
    NotFound(&'static str),
    /// BR5: the actor targets its own `Account`.
    #[error("own account")]
    OwnAccount,
    /// BR6: the change would leave no active Super Admin.
    #[error("last super admin")]
    LastSuperAdmin,
    /// OR1: a move onto itself or below itself.
    #[error("division cycle")]
    DivisionCycle,
    /// OR3: an active sub-Division blocks the hide.
    #[error("has children")]
    HasChildren,
    /// OR3: an `Account` in a Role of the Division blocks the hide.
    #[error("has accounts")]
    HasAccounts,
    /// OR3, OR5, OR6: the Division is hidden.
    #[error("inactive")]
    Inactive,
    /// The record is already in the target state.
    #[error("invalid state: {0}")]
    InvalidState(&'static str),
    /// BR18: the `version` sent is not the stored one (D12).
    #[error("stale version")]
    StaleVersion,
    #[error("email taken")]
    EmailTaken,
    /// OR8: a system Division, Position, or Role never changes.
    #[error("system record")]
    SystemRecord,
    /// OR5: the Division already has a Role of this Position.
    #[error("role exists")]
    RoleExists,
    /// OR4: something still uses the record.
    #[error("in use")]
    InUse,
    /// OR1: the structure is full.
    #[error("limit reached")]
    LimitReached,
    /// OR2: the name is used.
    #[error("name taken")]
    NameTaken,
    /// OR7: the new order does not name every normal Position once.
    #[error("order stale")]
    OrderStale,
    /// OR6: a key outside the registry. Carries the keys.
    #[error("unknown permission key")]
    UnknownKey(Vec<String>),
    /// OR6: a write key without its read key. Carries the missing read keys.
    #[error("missing prerequisite key")]
    MissingPrerequisite(Vec<String>),
    /// BR8: the actor does not hold what it grants. `path` is `permissions` or `all_permissions`.
    #[error("permission not held")]
    NotHeld {
        path: &'static str,
        keys: Vec<String>,
    },
    /// A field error the DTO validator cannot see (empty update, blank name).
    #[error("invalid {field}")]
    Invalid {
        field: &'static str,
        code: &'static str,
    },
    #[error("too many requests")]
    RateLimited { retry_after_secs: u64 },
    #[error("rate limit store unavailable")]
    LimitStoreUnavailable,
    #[error(transparent)]
    Page(#[from] PageError),
    #[error(transparent)]
    Db(sqlx::Error),
    #[error(transparent)]
    Password(#[from] PasswordError),
}

/// The BR6 and OR8 trigger messages become the business errors, also on commit (N2).
impl From<sqlx::Error> for AdminAccountsError {
    fn from(error: sqlx::Error) -> Self {
        if is_last_super_admin(&error) {
            Self::LastSuperAdmin
        } else if is_system_record(&error) {
            Self::SystemRecord
        } else {
            Self::Db(error)
        }
    }
}

impl From<RateLimitUnavailable> for AdminAccountsError {
    fn from(error: RateLimitUnavailable) -> Self {
        tracing::warn!(error = ?error, "rate limit store unavailable");
        Self::LimitStoreUnavailable
    }
}

fn coded(
    status: StatusCode,
    code: &'static str,
    message: &str,
    details: Option<Vec<FieldError>>,
) -> AppError {
    AppError::Coded {
        status,
        code,
        message: message.to_owned(),
        details,
    }
}

fn key_rows(path: &str, code: &str, keys: Vec<String>) -> Vec<FieldError> {
    keys.into_iter()
        .map(|key| FieldError {
            path: path.to_owned(),
            code: code.to_owned(),
            message: key,
        })
        .collect()
}

fn invalid_field(field: &'static str, code: &'static str) -> validator::ValidationErrors {
    let mut errors = validator::ValidationErrors::new();
    errors.add(field, validator::ValidationError::new(code));
    errors
}

impl From<AdminAccountsError> for AppError {
    fn from(err: AdminAccountsError) -> Self {
        use AdminAccountsError as E;
        let conflict = |code, message| coded(StatusCode::CONFLICT, code, message, None);
        match err {
            E::NotFound(what) => AppError::NotFound(format!("{what} not found")),
            E::OwnAccount => conflict("own_account", "use the own account pages for this action"),
            E::LastSuperAdmin => conflict("last_super_admin", "this would leave no Super Admin"),
            E::DivisionCycle => conflict("division_cycle", "a Division cannot move below itself"),
            E::HasChildren => conflict("has_children", "the Division has an active sub-Division"),
            E::HasAccounts => conflict("has_accounts", "an Account is in the Division"),
            E::Inactive => conflict("inactive", "the Division is inactive"),
            E::InvalidState(message) => AppError::InvalidState(message.to_owned()),
            E::StaleVersion => AppError::StaleVersion,
            E::EmailTaken => conflict("email_taken", "the email is already used"),
            E::SystemRecord => conflict("system_record", "a system record cannot change"),
            E::RoleExists => conflict("role_exists", "the Division already has this Position"),
            E::InUse => conflict("in_use", "something still uses this record"),
            E::LimitReached => conflict("limit_reached", "the organization is full"),
            E::NameTaken => conflict("name_taken", "the name is already used"),
            E::OrderStale => conflict("order_stale", "the Positions changed; reload and try again"),
            E::UnknownKey(keys) => coded(
                StatusCode::UNPROCESSABLE_ENTITY,
                "unknown_key",
                "a permission key is not known",
                Some(key_rows("permissions", "unknown_key", keys)),
            ),
            E::MissingPrerequisite(keys) => coded(
                StatusCode::UNPROCESSABLE_ENTITY,
                "missing_prerequisite",
                "a write key needs its read key",
                Some(key_rows("permissions", "missing_prerequisite", keys)),
            ),
            E::NotHeld { path, keys } => coded(
                StatusCode::FORBIDDEN,
                "permission_not_held",
                "the actor does not hold what it grants",
                Some(key_rows(path, "permission_not_held", keys)),
            ),
            E::Invalid { field, code } => AppError::Validation(invalid_field(field, code)),
            E::RateLimited { retry_after_secs } => AppError::TooManyRequests { retry_after_secs },
            E::LimitStoreUnavailable => AppError::ServiceUnavailable,
            E::Page(inner) => inner.into(),
            E::Db(inner) => db::app_error(inner),
            E::Password(PasswordError::TooCommon) => {
                AppError::Validation(invalid_field("password", "password_too_common"))
            }
            E::Password(inner) => AppError::Internal(inner.into()),
        }
    }
}
