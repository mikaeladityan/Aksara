//! Security headers on every API response, error responses included. The API serves JSON only,
//! so nothing may be sniffed, framed, or cached by default.

use axum::{
    http::{HeaderValue, header},
    response::Response,
};

/// Middleware for `axum::middleware::map_response`.
#[expect(clippy::unused_async, reason = "map_response takes an async function")]
pub async fn security_headers(mut res: Response) -> Response {
    let headers = res.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    // A handler that wants caching sets its own Cache-Control; keep it.
    headers
        .entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    res
}
