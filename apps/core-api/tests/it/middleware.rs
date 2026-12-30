use crate::common;

use axum::{
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use common::TestApp;
use sqlx::PgPool;

const REQUEST_ID: &str = "x-request-id";

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a bad request must abort the test"
)]
fn get_with_request_id(uri: &str, id: &str) -> Request<Body> {
    Request::get(uri)
        .header(REQUEST_ID, id)
        .body(Body::empty())
        .unwrap()
}

#[expect(
    clippy::expect_used,
    reason = "test helper: a missing header fails the test"
)]
fn request_id(headers: &HeaderMap) -> &str {
    headers
        .get(REQUEST_ID)
        .and_then(|v| v.to_str().ok())
        .expect("every response carries x-request-id")
}

/// Same shape as `packages/web-core/src/request-id.ts`: 8 to 64 of `[A-Za-z0-9-]`.
fn is_safe(id: &str) -> bool {
    (8..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

#[sqlx::test]
async fn safe_inbound_request_id_is_echoed(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app
        .send(get_with_request_id("/health", "bff-req-0123abcd"))
        .await;

    assert_eq!(request_id(res.headers()), "bff-req-0123abcd");
}

#[sqlx::test]
async fn unsafe_inbound_request_id_is_replaced(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let too_long = "a".repeat(65);

    for bad in [
        "short",
        "has_underscore_1234",
        "has space 12345",
        too_long.as_str(),
    ] {
        let res = app.send(get_with_request_id("/health", bad)).await;

        let id = request_id(res.headers());
        assert_ne!(id, bad);
        assert!(is_safe(id), "generated id {id:?} has an unsafe shape");
    }
}

#[sqlx::test]
async fn missing_request_id_is_generated_per_request(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let first = app.get("/health", None).await;
    let second = app.get("/health", None).await;

    let (a, b) = (request_id(first.headers()), request_id(second.headers()));
    assert!(is_safe(a) && is_safe(b));
    assert_ne!(a, b);
}

fn assert_security_headers(headers: &HeaderMap) {
    let get = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    assert_eq!(get("x-content-type-options"), Some("nosniff"));
    assert_eq!(
        get("content-security-policy"),
        Some("default-src 'none'; frame-ancestors 'none'")
    );
    assert_eq!(get("referrer-policy"), Some("no-referrer"));
    assert_eq!(get("cache-control"), Some("no-store"));
    assert!(headers.contains_key(REQUEST_ID));
}

#[sqlx::test]
async fn success_response_has_security_headers(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/health", None).await;

    assert_eq!(res.status(), StatusCode::OK);
    assert_security_headers(res.headers());
}

#[sqlx::test]
async fn not_found_response_has_security_headers(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/api/v1/does-not-exist", None).await;

    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_security_headers(res.headers());
}

#[sqlx::test]
async fn payload_too_large_response_has_security_headers(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let size = 1024 * 1024 + 1;
    let request = Request::post("/health")
        .header(header::CONTENT_LENGTH, size)
        .body(Body::from(vec![b'x'; size]))
        .unwrap();

    let res = app.send(request).await;

    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_security_headers(res.headers());
}

/// Collects the JSON log lines of one test.
#[derive(Clone, Default)]
struct Sink(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut out) = self.0.lock() {
            out.extend_from_slice(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Sink {
    /// The lines of finished requests.
    fn requests(&self) -> Vec<serde_json::Value> {
        let bytes = self.0.lock().map(|out| out.clone()).unwrap_or_default();
        String::from_utf8_lossy(&bytes)
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|line| line["message"] == "request finished")
            .collect()
    }
}

#[sqlx::test]
async fn each_request_leaves_one_line_with_route_status_and_time(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let sink = Sink::default();
    let writer = sink.clone();
    let _guard = platform::test_support::capture_logs(
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .with_env_filter("info")
            .with_writer(move || writer.clone())
            .finish(),
    );

    app.get(
        "/admin/accounts/0197b1c2-0000-7000-8000-000000000000?q=budi%40example.com",
        None,
    )
    .await;
    app.get("/no/such/budi@example.com", None).await;
    app.get("/health", None).await;

    let lines = sink.requests();
    let summary: Vec<_> = lines
        .iter()
        .map(|l| {
            (
                l["level"].clone(),
                l["span"]["route"].clone(),
                l["status"].clone(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("WARN".into(), "/admin/accounts/{id}".into(), 401.into()),
            ("INFO".into(), "unmatched".into(), 404.into()),
        ],
        "a health probe writes no line"
    );
    assert!(lines.iter().all(|l| l["latency_ms"].is_u64()), "{lines:?}");
    assert!(!format!("{lines:?}").contains("budi"), "{lines:?}");
}

#[sqlx::test]
async fn a_401_names_the_scheme(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/admin/me", None).await;

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(res.headers()[header::WWW_AUTHENTICATE], "Bearer");
}
