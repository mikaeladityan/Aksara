use axum::http::StatusCode;
use platform::{
    auth::{PasswordError, TokenError},
    error::AppError,
    rate_limit::RateLimitUnavailable,
};

#[derive(Debug, thiserror::Error)]
pub(super) enum PortalAuthError {
    /// Unknown email, wrong password, locked account, or an account without a password. One
    /// variant for every cause (BR7).
    #[error("email or password is wrong")]
    InvalidCredentials,
    /// A mail link that ended, was used, was replaced, or is forged. One answer gives no hint.
    #[error("the link is invalid or expired")]
    LinkInvalid,
    /// The limit per client address (BR22).
    #[error("too many sign-in attempts")]
    RateLimited { retry_after_secs: u64 },
    /// Redis is down, so the limit cannot be checked: the request fails closed.
    #[error("rate limit store unavailable")]
    LimitStoreUnavailable,
    /// A wrong `current_password`. A field error, not a 401: the caller is signed in.
    #[error("current password is wrong")]
    WrongCurrentPassword,
    #[error("the new password is the current one")]
    SamePassword,
    /// The account came from Google and has no password yet (BR15).
    #[error("the account has no password")]
    NoPassword,
    /// The failure counter reached the lock; the signed-in caller waits (BR23).
    #[error("account is locked")]
    AccountLocked { retry_after_secs: u64 },
    /// The session is not live or not the caller's own (S05).
    #[error("session not found")]
    SessionNotFound,
    /// The account of a valid session is gone.
    #[error("account not found")]
    AccountNotFound,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    #[error(transparent)]
    Password(#[from] PasswordError),
    #[error(transparent)]
    Token(#[from] TokenError),
}

impl From<RateLimitUnavailable> for PortalAuthError {
    fn from(error: RateLimitUnavailable) -> Self {
        tracing::warn!(error = ?error, "rate limit store unavailable");
        Self::LimitStoreUnavailable
    }
}

impl From<PortalAuthError> for AppError {
    fn from(err: PortalAuthError) -> Self {
        match err {
            PortalAuthError::InvalidCredentials => AppError::InvalidCredentials,
            PortalAuthError::RateLimited { retry_after_secs }
            | PortalAuthError::AccountLocked { retry_after_secs } => {
                AppError::TooManyRequests { retry_after_secs }
            }
            PortalAuthError::LinkInvalid => AppError::Coded {
                status: StatusCode::NOT_FOUND,
                code: "link_invalid",
                message: "the link is invalid or expired".to_owned(),
                details: None,
            },
            PortalAuthError::LimitStoreUnavailable => AppError::ServiceUnavailable,
            PortalAuthError::WrongCurrentPassword => field_error(
                "current_password",
                "wrong_password",
                "current password is wrong",
            ),
            PortalAuthError::SamePassword => field_error(
                "new_password",
                "same_password",
                "the new password must differ from the current one",
            ),
            PortalAuthError::NoPassword => AppError::Coded {
                status: StatusCode::CONFLICT,
                code: "no_password",
                message: "the account has no password".to_owned(),
                details: None,
            },
            PortalAuthError::SessionNotFound => AppError::NotFound("session not found".to_owned()),
            PortalAuthError::AccountNotFound => AppError::Unauthorized,
            PortalAuthError::Db(inner) => platform::db::app_error(inner),
            PortalAuthError::Password(PasswordError::TooCommon) => field_error(
                "new_password",
                "password_too_common",
                "the password is too common",
            ),
            PortalAuthError::Password(inner) => AppError::Internal(inner.into()),
            PortalAuthError::Token(inner) => AppError::Internal(inner.into()),
        }
    }
}

/// The 422 body: one field error.
fn field_error(field: &'static str, code: &'static str, message: &'static str) -> AppError {
    let mut errors = validator::ValidationErrors::new();
    errors.add(
        field,
        validator::ValidationError::new(code).with_message(message.into()),
    );
    AppError::Validation(errors)
}
