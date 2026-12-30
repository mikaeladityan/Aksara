use axum::http::StatusCode;

use super::mfa::MfaError;
use platform::{
    auth::{PasswordError, TokenError},
    error::AppError,
    rate_limit::RateLimitUnavailable,
};

#[derive(Debug, thiserror::Error)]
pub(super) enum AdminAuthError {
    /// Unknown email, wrong password, locked, or suspended. One variant for every cause (BR3).
    #[error("email or password is wrong")]
    InvalidCredentials,
    /// The per-IP login limit (BR5).
    #[error("too many login attempts")]
    RateLimited { retry_after_secs: u64 },
    /// Redis is down, so the limit cannot be checked. Login fails closed (plan N5).
    #[error("rate limit store unavailable")]
    LimitStoreUnavailable,
    /// A wrong `current_password` on a password change. A field error (422), not a 401: the
    /// caller is signed in (BR15).
    #[error("current password is wrong")]
    WrongCurrentPassword,
    /// The new password is the current one. A temporary password is known to the operator who set
    /// it, so a forced change must replace it.
    #[error("the new password is the current one")]
    SamePassword,
    /// The failure counter reached the lock; the caller waits (BR15).
    #[error("account is locked")]
    AccountLocked { retry_after_secs: u64 },
    /// The challenge is old, or the `Account` changed since the password was checked (BR27).
    #[error("the sign-in must start again")]
    ChallengeExpired,
    /// A wrong or used code in the second step of a sign-in (BR28).
    #[error("the code is wrong")]
    InvalidLoginCode,
    /// The same in a signed-in session: a field error, because a 401 would end the session.
    #[error("the code is wrong")]
    InvalidCode,
    #[error("MFA is already on")]
    MfaAlreadyEnrolled,
    #[error("the MFA enrollment was not started")]
    MfaNotStarted,
    #[error(transparent)]
    Mfa(#[from] MfaError),
    /// The session is not live or not the caller's own (S05).
    #[error("session not found")]
    SessionNotFound,
    /// The `Account` of a valid session is gone (a race with a delete in a later module).
    #[error("account not found")]
    AccountNotFound,
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    #[error(transparent)]
    Password(#[from] PasswordError),
    #[error(transparent)]
    Token(#[from] TokenError),
}

impl From<RateLimitUnavailable> for AdminAuthError {
    fn from(error: RateLimitUnavailable) -> Self {
        tracing::warn!(error = ?error, "rate limit store unavailable");
        Self::LimitStoreUnavailable
    }
}

impl From<AdminAuthError> for AppError {
    fn from(err: AdminAuthError) -> Self {
        match err {
            AdminAuthError::InvalidCredentials => AppError::InvalidCredentials,
            AdminAuthError::RateLimited { retry_after_secs } => {
                AppError::TooManyRequests { retry_after_secs }
            }
            AdminAuthError::LimitStoreUnavailable => AppError::ServiceUnavailable,
            AdminAuthError::WrongCurrentPassword => field_error(
                "current_password",
                "wrong_password",
                "current password is wrong",
            ),
            AdminAuthError::SamePassword => field_error(
                "new_password",
                "same_password",
                "the new password must differ from the current one",
            ),
            AdminAuthError::AccountLocked { retry_after_secs } => {
                AppError::TooManyRequests { retry_after_secs }
            }
            AdminAuthError::ChallengeExpired => coded(
                StatusCode::UNAUTHORIZED,
                "challenge_expired",
                "the sign-in must start again",
            ),
            AdminAuthError::InvalidLoginCode => coded(
                StatusCode::UNAUTHORIZED,
                "invalid_code",
                "the code is wrong",
            ),
            AdminAuthError::InvalidCode => field_error("code", "invalid_code", "the code is wrong"),
            AdminAuthError::MfaAlreadyEnrolled => coded(
                StatusCode::CONFLICT,
                "mfa_already_enrolled",
                "MFA is already on",
            ),
            AdminAuthError::MfaNotStarted => coded(
                StatusCode::CONFLICT,
                "mfa_not_started",
                "the MFA enrollment was not started",
            ),
            AdminAuthError::Mfa(inner) => AppError::Internal(inner.into()),
            AdminAuthError::SessionNotFound => AppError::NotFound("session not found".to_owned()),
            AdminAuthError::AccountNotFound => AppError::Unauthorized,
            AdminAuthError::Db(inner) => platform::db::app_error(inner),
            AdminAuthError::Password(PasswordError::TooCommon) => field_error(
                "new_password",
                "password_too_common",
                "the password is too common",
            ),
            AdminAuthError::Password(inner) => AppError::Internal(inner.into()),
            AdminAuthError::Token(inner) => AppError::Internal(inner.into()),
        }
    }
}

fn coded(status: StatusCode, code: &'static str, message: &str) -> AppError {
    AppError::Coded {
        status,
        code,
        message: message.to_owned(),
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

#[cfg(test)]
mod tests {
    use axum::{http::StatusCode, response::IntoResponse};

    use super::AdminAuthError;
    use platform::error::AppError;

    async fn answer(error: AdminAuthError) -> (StatusCode, serde_json::Value) {
        let response = AppError::from(error).into_response();
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        (status, serde_json::from_slice(&body).unwrap())
    }

    #[tokio::test]
    async fn a_wrong_current_password_is_422_on_the_current_password_field() {
        let (status, body) = answer(AdminAuthError::WrongCurrentPassword).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["code"], "validation_failed");
        assert_eq!(body["details"][0]["path"], "current_password");
    }

    #[tokio::test]
    async fn a_hash_or_token_failure_is_a_generic_500_that_names_nothing() {
        // E04, E05: the typed errors render as the generic internal error.
        for error in [
            AdminAuthError::Password(platform::auth::PasswordError::Hash),
            AdminAuthError::Token(platform::auth::TokenError::Paseto("encrypt: x".to_owned())),
        ] {
            let (status, body) = answer(error).await;

            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(body["code"], "internal");
            assert_eq!(body["message"], "internal server error");
        }
    }

    #[tokio::test]
    async fn a_locked_account_is_429_a_foreign_session_is_404_and_a_gone_account_is_401() {
        assert_eq!(
            answer(AdminAuthError::AccountLocked {
                retry_after_secs: 60
            })
            .await
            .0,
            StatusCode::TOO_MANY_REQUESTS
        );
        assert_eq!(
            answer(AdminAuthError::SessionNotFound).await.0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            answer(AdminAuthError::AccountNotFound).await.0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            answer(AdminAuthError::InvalidCredentials).await.1["code"],
            "invalid_credentials"
        );
        assert_eq!(
            answer(AdminAuthError::LimitStoreUnavailable).await.0,
            StatusCode::SERVICE_UNAVAILABLE
        );
    }
}
