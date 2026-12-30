use crate::common;

use axum::http::StatusCode;
use common::TestApp;
use sqlx::PgPool;

#[sqlx::test]
async fn health_returns_ok_without_a_token(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/health", None).await;

    assert_eq!(res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(&bytes[..], b"ok");
}

#[sqlx::test]
async fn unknown_route_returns_not_found_with_error_body(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/api/v1/does-not-exist", None).await;

    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_json(&res);
    assert_eq!(common::body_json(res).await["code"], "not_found");
}

#[sqlx::test]
async fn wrong_method_returns_method_not_allowed_with_error_body(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.delete("/health", None).await;

    assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_json(&res);
    assert_eq!(common::body_json(res).await["code"], "method_not_allowed");
}

#[sqlx::test]
async fn body_over_the_limit_returns_payload_too_large_with_error_body(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let size = 1024 * 1024 + 1;
    let request = axum::http::Request::post("/health")
        .header(axum::http::header::CONTENT_LENGTH, size)
        .body(axum::body::Body::from(vec![b'x'; size]))
        .unwrap();

    let res = app.send(request).await;

    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_json(&res);
    assert_eq!(common::body_json(res).await["code"], "payload_too_large");
}

#[sqlx::test]
async fn openapi_document_lists_health(pool: PgPool) {
    drop(pool);

    let (_, openapi) = core_api::router();

    assert!(openapi.paths.paths.contains_key("/health"));
}

fn assert_json(res: &axum::response::Response) {
    let content_type = res.headers().get(axum::http::header::CONTENT_TYPE);
    assert_eq!(
        content_type.and_then(|v| v.to_str().ok()),
        Some("application/json")
    );
}

#[sqlx::test]
async fn invalid_bearer_token_is_rejected_with_error_body(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/admin/me", Some("not-a-real-token")).await;

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    let body = common::body_json(res).await;
    assert_eq!(body["code"], "unauthorized");
}

/// Router whose Redis points at a closed local port, so every `PING` fails.
#[expect(
    clippy::unwrap_used,
    reason = "test helper: a setup failure must abort the test"
)]
fn app_with_dead_redis(pool: PgPool) -> axum::Router {
    // Bind and drop a listener: nothing listens on that port afterwards.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let client = redis::Client::open(format!("redis://127.0.0.1:{port}/9")).unwrap();
    let config = redis::aio::ConnectionManagerConfig::new()
        .set_connection_timeout(Some(std::time::Duration::from_millis(200)))
        .set_number_of_retries(0);
    let redis = redis::aio::ConnectionManager::new_lazy_with_config(client, config).unwrap();
    let app_pool = common::runtime_role_pool(&pool);
    let state =
        core_api::AppState::new(app_pool, redis, core_api::config::Config::for_tests()).unwrap();
    core_api::app(state)
}

#[expect(
    clippy::unwrap_used,
    reason = "test helper: a missing message fails the test"
)]
async fn assert_not_ready(res: axum::response::Response) {
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_json(&res);
    let body = common::body_json(res).await;
    assert_eq!(body["code"], "service_unavailable");
    // No driver text: the message must not name the failing dependency's internals (S03).
    let message = body["message"].as_str().unwrap().to_lowercase();
    for leak in [
        "redis",
        "postgres",
        "pool",
        "connection",
        "refused",
        "127.0.0.1",
    ] {
        assert!(!message.contains(leak), "message leaks {leak:?}: {message}");
    }
}

#[sqlx::test]
async fn ready_returns_ok_when_database_and_redis_answer(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.get("/health/ready", None).await;

    assert_eq!(res.status(), StatusCode::OK);
}

#[sqlx::test]
async fn ready_returns_service_unavailable_when_the_database_is_down(pool: PgPool) {
    let app = TestApp::new(pool).await;
    app.app_pool().close().await;

    assert_not_ready(app.get("/health/ready", None).await).await;
}

#[sqlx::test]
async fn ready_returns_service_unavailable_when_redis_is_down(pool: PgPool) {
    use tower::ServiceExt;
    let app = app_with_dead_redis(pool);
    let request = axum::http::Request::get("/health/ready")
        .body(axum::body::Body::empty())
        .unwrap();

    assert_not_ready(app.oneshot(request).await.unwrap()).await;
}

#[sqlx::test]
async fn openapi_document_lists_ready(pool: PgPool) {
    drop(pool);

    let (_, openapi) = core_api::router();

    assert!(openapi.paths.paths.contains_key("/health/ready"));
}

/// A flood of readiness calls runs at most one dependency check per second: a call right after
/// a successful check answers from the cache, even when the database has gone away since.
#[sqlx::test]
async fn ready_answers_from_a_short_cache(pool: PgPool) {
    let app = TestApp::new(pool).await;
    assert_eq!(
        app.get("/health/ready", None).await.status(),
        StatusCode::OK
    );
    app.app_pool().close().await;

    let res = app.get("/health/ready", None).await;

    assert_eq!(res.status(), StatusCode::OK);
}
