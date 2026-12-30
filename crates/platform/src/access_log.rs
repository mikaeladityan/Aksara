//! One log line per finished request. The alerts of docs/conventions/operations.md read it.

use std::time::Instant;

use axum::{
    extract::{MatchedPath, Request},
    middleware::Next,
    response::Response,
};
use tracing::{Instrument, Span};

use crate::request_id;

/// Runs the request in a span with its method, route, and id, and logs the result. The route is the
/// pattern (`/admin/accounts/{id}`): a real path or a query can hold personal data (S03).
pub async fn access_log(req: Request, next: Next) -> Response {
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map_or("unmatched", MatchedPath::as_str)
        .to_owned();
    // A probe every few seconds would hide the real traffic. A failed one logs itself.
    if route.starts_with("/health") {
        return next.run(req).await;
    }
    let span = tracing::info_span!(
        "request",
        method = %req.method(),
        route,
        request_id = %request_id::of(&req),
    );
    let mut line = Line {
        span: span.clone(),
        started: Instant::now(),
        status: None,
    };
    let res = next.run(req).instrument(span).await;
    line.status = Some(res.status().as_u16());
    res
}

/// Writes the line when it is dropped, so a request that the client gave up leaves one too (C07).
struct Line {
    span: Span,
    started: Instant,
    status: Option<u16>,
}

impl Drop for Line {
    fn drop(&mut self) {
        let _entered = self.span.enter();
        let latency_ms = u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX);
        match self.status {
            // 499 is a common mark for "the client left". It never goes over the wire.
            None => tracing::warn!(status = 499, latency_ms, "request finished"),
            Some(status @ (401 | 403 | 429 | 500..)) => {
                tracing::warn!(status, latency_ms, "request finished");
            }
            Some(status) => tracing::info!(status, latency_ms, "request finished"),
        }
    }
}
