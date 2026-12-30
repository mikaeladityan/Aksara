//! `x-request-id`: one id per request, in the trace span and on the response, so one call is
//! easy to find in the BFF log and the API log.

use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

tokio::task_local! {
    /// The id of the request that this task serves. Not visible in a spawned task.
    static CURRENT: String;
}

pub const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

/// Keeps a safe inbound id and replaces any other value, so a client cannot forge log lines.
/// The shape matches `packages/web-core/src/request-id.ts`: 8 to 64 of `[A-Za-z0-9-]`.
pub async fn request_id(mut req: Request, next: Next) -> Response {
    let id = match req.headers().get(&REQUEST_ID) {
        Some(value) if is_safe(value) => value.clone(),
        _ => new_id(),
    };
    req.headers_mut().insert(REQUEST_ID, id.clone());
    let text = id.to_str().unwrap_or_default().to_owned();
    let mut res = with_id(text, next.run(req)).await;
    res.headers_mut().insert(REQUEST_ID, id);
    res
}

/// Runs `work` as a part of the request `id`, so the audit log can name it.
pub(crate) async fn with_id<F: Future>(id: impl Into<String>, work: F) -> F::Output {
    CURRENT.scope(id.into(), work).await
}

/// The id of the running request. `None` in a job, a command, and a spawned task.
pub fn current() -> Option<String> {
    CURRENT.try_with(Clone::clone).ok()
}

/// The request id for the trace span. Empty only if the middleware did not run.
pub fn of(req: &Request) -> &str {
    req.headers()
        .get(&REQUEST_ID)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
}

fn is_safe(value: &HeaderValue) -> bool {
    let bytes = value.as_bytes();
    (8..=64).contains(&bytes.len())
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
}

fn new_id() -> HeaderValue {
    let mut buf = Uuid::encode_buffer();
    // A hyphenated UUID is ASCII, so it is always a valid header value.
    HeaderValue::from_str(Uuid::now_v7().hyphenated().encode_lower(&mut buf))
        .unwrap_or_else(|_| HeaderValue::from_static("request-id-unavailable"))
}
