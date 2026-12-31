use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    Router,
    extract::{DefaultBodyLimit, Request, State},
    http::{HeaderName, Method, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use redis::aio::ConnectionManager;
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower_http::{
    catch_panic::CatchPanicLayer,
    cors::{AllowOrigin, CorsLayer},
    limit::RequestBodyLimitLayer,
};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_axum::{router::OpenApiRouter, routes};

use platform::{
    access_log::access_log,
    error::{AppError, ErrorBody, FieldError},
    headers, request_id,
};

use crate::{modules, permission::Permission, state::AppState};

const BODY_LIMIT_BYTES: usize = 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a stop waits for open connections: every request ends by itself before it.
pub const STOP_LIMIT: Duration = Duration::from_secs(40);
const READY_CHECK_TIMEOUT: Duration = Duration::from_secs(2);
const READY_CACHE_TTL: Duration = Duration::from_secs(1);
const IDEMPOTENCY_KEY: HeaderName = HeaderName::from_static("idempotency-key");
const EXPECTED_TENANT: HeaderName = HeaderName::from_static("x-expected-tenant");

/// `Permission` is registered here because no DTO references it; the frontend types permission keys
/// from this schema. `ErrorBody` is registered so the frontend has it before the first handler references it.
#[derive(OpenApi)]
#[openapi(
    info(title = "Aksara Core API", version = "1.0.0"),
    components(schemas(
        Permission,
        ErrorBody,
        FieldError,
        modules::admin::accounts::AdminAccountSort,
        platform::pagination::AdminSortDir,
    )),
    modifiers(&BearerAuth)
)]
struct ApiDoc;

struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        // Modifiers run before module routes add schemas, so `components` can still be `None`.
        openapi
            .components
            .get_or_insert_with(Default::default)
            .add_security_scheme(
                "bearer",
                SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
            );
    }
}

/// Routes and OpenAPI document without state. Used by `app`, `bin/openapi.rs`, and the contract
/// tests.
pub fn router() -> (Router<AppState>, utoipa::openapi::OpenApi) {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(health))
        .routes(routes!(health_ready))
        // Internal Admin routes live under `/admin` (S20), one `.nest` per module.
        .nest("/admin", modules::admin::accounts::router())
        .nest("/admin", modules::admin::auth::router())
        // Portal routes live under `/portal` (S20).
        .nest("/portal", modules::portal::auth::router())
        .nest("/portal", modules::portal::tenants::router())
        .split_for_parts()
}

/// Liveness probe. Public: no `Actor` extractor (S01).
#[utoipa::path(
    get,
    path = "/health",
    tag = "platform",
    extensions(("x-permission" = json!("public"))),
    responses((status = 200, description = "The API process is up", body = String, content_type = "text/plain"))
)]
async fn health() -> &'static str {
    "ok"
}

/// Readiness probe for the load balancer and the deploy. Public: no `Actor` extractor (S01).
/// Expose it only to the load balancer and the deploy, not to the internet (deploy docs).
/// Each check has its own timeout, so one hung dependency cannot hold the probe.
#[utoipa::path(
    get,
    path = "/health/ready",
    tag = "platform",
    extensions(("x-permission" = json!("public"))),
    responses(
        (status = 200, description = "Database and Redis answer", body = String, content_type = "text/plain"),
        (status = 503, description = "A dependency does not answer", body = ErrorBody)
    )
)]
async fn health_ready(
    State(db): State<PgPool>,
    State(redis): State<ConnectionManager>,
    State(cache): State<ReadinessCache>,
) -> Result<&'static str, AppError> {
    // Waiters queue on the mutex, not on a pool connection, and then read the cached result.
    // A flood of probes runs at most one dependency check per `READY_CACHE_TTL`.
    let mut last = cache.0.lock().await;
    let ready = match *last {
        Some((checked_at, ready)) if checked_at.elapsed() < READY_CACHE_TTL => ready,
        _ => {
            let ready = dependencies_ready(&db, redis).await;
            *last = Some((Instant::now(), ready));
            ready
        }
    };
    drop(last);
    if ready {
        Ok("ready")
    } else {
        Err(AppError::ServiceUnavailable)
    }
}

/// Last readiness result and when it was taken.
#[derive(Clone, Default)]
pub(crate) struct ReadinessCache(Arc<Mutex<Option<(Instant, bool)>>>);

async fn dependencies_ready(db: &PgPool, mut redis: ConnectionManager) -> bool {
    let database = tokio::time::timeout(READY_CHECK_TIMEOUT, sqlx::query("SELECT 1").execute(db));
    let ping = redis::cmd("PING");
    let queue = tokio::time::timeout(READY_CHECK_TIMEOUT, ping.query_async::<String>(&mut redis));
    let (database, queue) = tokio::join!(database, queue);
    let database_ok = matches!(database, Ok(Ok(_)));
    let queue_ok = matches!(queue, Ok(Ok(ref pong)) if pong == "PONG");
    if !(database_ok && queue_ok) {
        // The log names the failing dependency; the response does not (S03).
        tracing::warn!(database_ok, redis_ok = queue_ok, "readiness check failed");
    }
    database_ok && queue_ok
}

/// The full application with middleware and state. Used by `main.rs` and integration tests.
pub fn app(state: AppState) -> Router {
    let (routes, _) = router();
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(state.config.cors_origins.clone()))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            request_id::REQUEST_ID,
            IDEMPOTENCY_KEY,
            EXPECTED_TENANT,
        ])
        .expose_headers([request_id::REQUEST_ID]);

    routes
        .fallback(|| async { AppError::NotFound("route not found".to_owned()) })
        .method_not_allowed_fallback(|| async { AppError::MethodNotAllowed })
        .layer(middleware::from_fn_with_state(
            state.admin_auth.clone(),
            modules::admin::auth::authenticate_admin,
        ))
        .layer(middleware::from_fn_with_state(
            state.portal_auth.clone(),
            modules::portal::auth::authenticate_portal,
        ))
        .layer(middleware::from_fn(timeout))
        .layer(DefaultBodyLimit::max(BODY_LIMIT_BYTES))
        .layer(RequestBodyLimitLayer::new(BODY_LIMIT_BYTES))
        .layer(middleware::map_response(body_limit_error_body))
        .layer(CatchPanicLayer::custom(|_panic| {
            AppError::Internal(anyhow::anyhow!("handler panicked")).into_response()
        }))
        .layer(cors)
        .layer(middleware::from_fn(access_log))
        .layer(middleware::map_response(headers::security_headers))
        // Outermost, so the log line and every response, even a CORS preflight, see the id.
        .layer(middleware::from_fn(request_id::request_id))
        .with_state(state)
}

/// `RequestBodyLimitLayer` answers an oversized `Content-Length` with a plain-text 413 before any
/// handler runs. Replace it with the normal error body (H05).
async fn body_limit_error_body(res: Response) -> Response {
    let is_json = res
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|v| v.as_bytes().starts_with(b"application/json"));
    if res.status() == axum::http::StatusCode::PAYLOAD_TOO_LARGE && !is_json {
        AppError::PayloadTooLarge.into_response()
    } else {
        res
    }
}

/// Ends a slow request with a 504 in the normal error body (H05).
async fn timeout(req: Request, next: Next) -> Response {
    match tokio::time::timeout(REQUEST_TIMEOUT, next.run(req)).await {
        Ok(res) => res,
        Err(_) => AppError::Timeout.into_response(),
    }
}
