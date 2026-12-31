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
    /// No Google client, or Google does not answer.
    #[error("Google sign-in is not available")]
    GoogleUnavailable,
    /// A forged, ended, repeated, or foreign return of Google.
    #[error("the Google sign-in could not be checked")]
    GoogleFlowInvalid,
    /// BR18.
    #[error("Google did not verify the email")]
    GoogleEmailUnverified,
    /// A new address that Google does not own (BR28).
    #[error("confirm the email by the registration link first")]
    GoogleConfirmEmail,
    /// The account or the identity is linked to another one (BR20, BR25).
    #[error("another Google identity is linked")]
    GoogleOtherIdentity,
    /// The link step came too late, or the password changed meanwhile (BR19).
    #[error("the link challenge ended")]
    ChallengeExpired,
    /// The limit per client address (BR22).
    #[error("too many sign-in attempts")]
    RateLimited { retry_after_secs: u64 },
    /// Redis is down, so the limit cannot be checked: the request fails closed.
    #[error("rate limit store unavailable")]
    LimitStoreUnavailable,
    /// The password behind a mail link is too common. Its own variant: the field of that request is
    /// `password`, not `new_password`.
    #[error("the password is too common")]
    LinkPasswordTooCommon,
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
            err @ (PortalAuthError::LinkInvalid
            | PortalAuthError::NoPassword
            | PortalAuthError::GoogleUnavailable
            | PortalAuthError::GoogleFlowInvalid
            | PortalAuthError::GoogleEmailUnverified
            | PortalAuthError::GoogleConfirmEmail
            | PortalAuthError::GoogleOtherIdentity
            | PortalAuthError::ChallengeExpired) => refusal(&err),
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
            PortalAuthError::SessionNotFound => AppError::NotFound("session not found".to_owned()),
            PortalAuthError::AccountNotFound => AppError::Unauthorized,
            PortalAuthError::Db(inner) => platform::db::app_error(inner),
            PortalAuthError::LinkPasswordTooCommon => field_error(
                "password",
                "password_too_common",
                "the password is too common",
            ),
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

/// A refusal with its own stable code. The message is the one of the error.
fn refusal(err: &PortalAuthError) -> AppError {
    let (status, code) = match err {
        PortalAuthError::LinkInvalid => (StatusCode::NOT_FOUND, "link_invalid"),
        PortalAuthError::NoPassword => (StatusCode::CONFLICT, "no_password"),
        PortalAuthError::GoogleUnavailable => {
            (StatusCode::SERVICE_UNAVAILABLE, "google_unavailable")
        }
        PortalAuthError::GoogleFlowInvalid => (StatusCode::UNAUTHORIZED, "google_flow_invalid"),
        PortalAuthError::GoogleEmailUnverified => {
            (StatusCode::UNPROCESSABLE_ENTITY, "google_email_unverified")
        }
        PortalAuthError::GoogleConfirmEmail => (StatusCode::CONFLICT, "google_confirm_email"),
        PortalAuthError::GoogleOtherIdentity => (StatusCode::CONFLICT, "google_other_identity"),
        PortalAuthError::ChallengeExpired => (StatusCode::UNAUTHORIZED, "challenge_expired"),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
    };
    AppError::Coded {
        status,
        code,
        message: err.to_string(),
        details: None,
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
