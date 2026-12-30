use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::{
        HeaderValue, StatusCode,
        header::{RETRY_AFTER, WWW_AUTHENTICATE},
    },
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

/// Body of every error response.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    /// Stable code for the client to switch on: bad_request, unauthorized, forbidden,
    /// not_found, method_not_allowed, conflict, payload_too_large, validation_failed, internal,
    /// timeout, invalid_state, stale_version, idempotency_key_reused, idempotency_in_progress,
    /// service_unavailable, rate_limited, invalid_credentials, invalid_link.
    pub code: String,
    /// Message that is safe to show to the user.
    pub message: String,
    /// Per-field errors. Holds validation errors (422 validation_failed) and business rejection
    /// details, for example 403 permission_not_held with path `permissions` or `position_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<FieldError>>,
}

/// One field-level failure: a validation error or a business rejection detail. Never carries
/// the submitted value.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FieldError {
    /// Dotted path to the field or request part: `name`, `lines.0.qty`, `permissions`.
    pub path: String,
    /// Rule code from `validator`: `length`, `range`, `email`, or a custom code.
    pub code: String,
    /// The rule's message (written in Indonesian, FU08), or the code when the rule has none.
    pub message: String,
}

/// Upper bound on `details`, so one huge payload cannot produce a huge response.
const MAX_FIELD_ERRORS: usize = 50;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    BadRequest(String),
    #[error("validation failed")]
    Validation(#[from] validator::ValidationErrors),
    #[error(transparent)]
    JsonRejection(#[from] JsonRejection),
    /// A malformed path parameter or query string (H03).
    #[error(transparent)]
    PathRejection(#[from] PathRejection),
    #[error(transparent)]
    QueryRejection(#[from] QueryRejection),
    /// No route matches the HTTP method (axum's method-not-allowed fallback).
    #[error("method not allowed")]
    MethodNotAllowed,
    /// `RequestBodyLimitLayer` refused the request by its `Content-Length` (S06).
    #[error("request body too large")]
    PayloadTooLarge,
    #[error("authentication required")]
    Unauthorized,
    /// Login failed. One message for every cause, so the answer does not reveal whether the
    /// email exists, the password was wrong, or the account is locked or suspended (S15).
    #[error("email or password is wrong")]
    InvalidCredentials,
    /// A one-time link (confirm or reset) is unknown, used, or expired. One answer for every
    /// cause, so the link state is not revealed (AB8).
    #[error("link is invalid or expired")]
    InvalidLink,
    #[error("permission denied")]
    Forbidden,
    /// The Account must change its password before any other call (BR2, N6).
    #[error("password change required")]
    PasswordChangeRequired,
    /// A business refusal with its own stable `code` and an optional field list (N7). A module
    /// builds it in its `From<ModuleError> for AppError`.
    #[error("{message}")]
    Coded {
        status: StatusCode,
        code: &'static str,
        message: String,
        details: Option<Vec<FieldError>>,
    },
    /// The request ran longer than `REQUEST_TIMEOUT` (the timeout middleware in `app.rs`).
    #[error("request timed out")]
    Timeout,
    /// A dependency (database or Redis) did not answer the readiness check. The message never
    /// names the dependency or carries driver text (S03).
    #[error("service not ready")]
    ServiceUnavailable,
    /// A conditional UPDATE matched no row: the record is not in the expected status (D12).
    #[error("{0}")]
    InvalidState(String),
    /// The `version` the client sent is old: someone else saved first (D12).
    #[error("the record changed; reload and try again")]
    StaleVersion,
    /// Same `Idempotency-Key` with a different request body (S11).
    #[error("idempotency key reused with a different request")]
    IdempotencyKeyReused,
    /// Same `Idempotency-Key` while the first request still runs (S11).
    #[error("a request with this idempotency key is still running")]
    IdempotencyInProgress,
    /// A rate limit or an account lock refused the request (S15). `Retry-After` carries the wait.
    #[error("too many requests; retry later")]
    TooManyRequests { retry_after_secs: u64 },
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl AppError {
    /// HTTP status and the stable `ErrorBody.code` for each variant.
    fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            Self::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            Self::MethodNotAllowed => (StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed"),
            Self::PayloadTooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            // DefaultBodyLimit surfaces as a JsonRejection with status 413.
            Self::JsonRejection(rejection)
                if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE =>
            {
                (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large")
            }
            Self::BadRequest(_)
            | Self::JsonRejection(_)
            | Self::PathRejection(_)
            | Self::QueryRejection(_) => (StatusCode::BAD_REQUEST, "bad_request"),
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validation_failed"),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::InvalidCredentials => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
            Self::InvalidLink => (StatusCode::BAD_REQUEST, "invalid_link"),
            Self::Forbidden => (StatusCode::FORBIDDEN, "forbidden"),
            Self::PasswordChangeRequired => (StatusCode::FORBIDDEN, "password_change_required"),
            Self::Coded { status, code, .. } => (*status, code),
            Self::Timeout => (StatusCode::GATEWAY_TIMEOUT, "timeout"),
            Self::ServiceUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "service_unavailable"),
            Self::InvalidState(_) => (StatusCode::CONFLICT, "invalid_state"),
            Self::StaleVersion => (StatusCode::CONFLICT, "stale_version"),
            Self::IdempotencyKeyReused => {
                (StatusCode::UNPROCESSABLE_ENTITY, "idempotency_key_reused")
            }
            Self::IdempotencyInProgress => (StatusCode::CONFLICT, "idempotency_in_progress"),
            Self::TooManyRequests { .. } => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();
        let details = match &self {
            Self::Validation(errors) => Some(field_errors(errors)),
            Self::Coded { details, .. } => details.as_ref().map(|rows| {
                rows.iter()
                    .map(|row| FieldError {
                        path: row.path.clone(),
                        code: row.code.clone(),
                        message: row.message.clone(),
                    })
                    .collect()
            }),
            _ => None,
        };
        let message = match &self {
            // E04: the full error goes to the log once; the client gets a generic message.
            Self::Internal(err) => {
                tracing::error!(error = ?err, "internal error");
                "internal server error".to_owned()
            }
            // E04, S03: the rejection text quotes the submitted value (`invalid type: string
            // "..."`). Log the status only and return a fixed message.
            Self::JsonRejection(rejection) => {
                tracing::debug!(status = %rejection.status(), "rejected JSON body");
                if status == StatusCode::PAYLOAD_TOO_LARGE {
                    "request body too large".to_owned()
                } else {
                    "invalid JSON body".to_owned()
                }
            }
            Self::PathRejection(rejection) => {
                tracing::debug!(status = %rejection.status(), "rejected path");
                "invalid path parameter".to_owned()
            }
            Self::QueryRejection(rejection) => {
                tracing::debug!(status = %rejection.status(), "rejected query string");
                "invalid query string".to_owned()
            }
            other => other.to_string(),
        };

        let mut response = (
            status,
            Json(ErrorBody {
                code: code.to_owned(),
                message,
                details,
            }),
        )
            .into_response();
        if status == StatusCode::UNAUTHORIZED {
            // RFC 9110 §15.5.2: a 401 names the scheme.
            response
                .headers_mut()
                .insert(WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        if let Self::TooManyRequests { retry_after_secs } = self {
            response
                .headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from(retry_after_secs));
        }
        response
    }
}

/// Flattens `ValidationErrors` into `FieldError`s (H05).
///
/// Never serialize `ValidationErrors` itself: `validator` derive adds the submitted value to
/// `params.value`, so a rejected password would come back in the 422 body.
fn field_errors(errors: &validator::ValidationErrors) -> Vec<FieldError> {
    use validator::ValidationErrorsKind as Kind;

    fn walk(errors: &validator::ValidationErrors, prefix: &str, out: &mut Vec<FieldError>) {
        for (field, kind) in errors.errors() {
            let path = if prefix.is_empty() {
                field.to_string()
            } else {
                format!("{prefix}.{field}")
            };
            match kind {
                Kind::Field(list) => out.extend(list.iter().map(|e| FieldError {
                    path: path.clone(),
                    code: e.code.to_string(),
                    message: e.message.as_deref().unwrap_or(&e.code).to_owned(),
                })),
                Kind::Struct(inner) => walk(inner, &path, out),
                Kind::List(items) => {
                    for (index, inner) in items {
                        walk(inner, &format!("{path}.{index}"), out);
                    }
                }
            }
        }
    }

    let mut out = Vec::new();
    walk(errors, "", &mut out);
    out.sort_by(|a, b| a.path.cmp(&b.path)); // stable order for clients and tests
    out.truncate(MAX_FIELD_ERRORS);
    out
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use axum::{
        Json,
        body::Body,
        extract::FromRequest,
        http::{Request, header},
        response::IntoResponse,
    };
    use tracing_subscriber::{Layer, layer::Context, layer::SubscriberExt};

    use super::AppError;

    /// Collects every formatted field of every event.
    struct Capture(Arc<Mutex<String>>);

    impl<S: tracing::Subscriber> Layer<S> for Capture {
        fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
            struct Visit<'a>(&'a mut String);
            impl tracing::field::Visit for Visit<'_> {
                fn record_debug(&mut self, _f: &tracing::field::Field, v: &dyn std::fmt::Debug) {
                    self.0.push_str(&format!("{v:?} "));
                }
            }
            if let Ok(mut out) = self.0.lock() {
                event.record(&mut Visit(&mut out));
            }
        }
    }

    #[tokio::test]
    async fn invalid_credentials_is_401_with_its_own_code() {
        let response = AppError::InvalidCredentials.into_response();

        assert_eq!(response.status(), axum::http::StatusCode::UNAUTHORIZED);
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["code"], "invalid_credentials");
        assert_eq!(json["message"], "email or password is wrong");
    }

    #[tokio::test]
    async fn too_many_requests_is_429_with_retry_after() {
        let response = AppError::TooManyRequests {
            retry_after_secs: 42,
        }
        .into_response();

        assert_eq!(response.status(), axum::http::StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(response.headers().get(header::RETRY_AFTER).unwrap(), "42");
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["code"], "rate_limited");
    }

    #[tokio::test]
    async fn rejected_json_body_value_never_reaches_the_log() {
        let logged = Arc::new(Mutex::new(String::new()));
        let subscriber = tracing_subscriber::registry().with(Capture(Arc::clone(&logged)));
        let request = Request::builder()
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"pin":"rahasia-123"}"#))
            .unwrap();
        let rejection = Json::<std::collections::HashMap<String, i64>>::from_request(request, &())
            .await
            .err()
            .unwrap();

        let guard = crate::test_support::capture_logs(subscriber);
        drop(AppError::from(rejection).into_response());
        drop(guard);

        let logged = logged.lock().unwrap();
        assert!(!logged.is_empty(), "the capture must see the log");
        assert!(!logged.contains("rahasia-123"), "{logged}");
    }
}
