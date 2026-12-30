//! S11 through HTTP: a test-only router with one POST that claims the key, writes one effect
//! row, and stores the response in the same transaction (T08, T07).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a setup failure must abort the test"
)]

use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
};
use platform::{
    IdempotencyKey, ValidatedJson,
    error::AppError,
    idempotency::{self, Claim, Scope},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use validator::Validate;

const ACTOR: Uuid = Uuid::from_u128(0x0192_0000_0000_7000_8000_0000_0000_0001);
#[derive(Debug, Serialize, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
struct PayInput {
    #[validate(range(min = 1))]
    amount: i64,
}

/// One handler per operation name, so the same key and body can hit two operations.
async fn pay(
    State(db): State<PgPool>,
    key: IdempotencyKey,
    ValidatedJson(input): ValidatedJson<PayInput>,
) -> Result<Response, AppError> {
    effect(db, "payments.record", key, input).await
}

async fn refund(
    State(db): State<PgPool>,
    key: IdempotencyKey,
    ValidatedJson(input): ValidatedJson<PayInput>,
) -> Result<Response, AppError> {
    effect(db, "refunds.record", key, input).await
}

async fn effect(
    db: PgPool,
    operation: &'static str,
    IdempotencyKey(key): IdempotencyKey,
    input: PayInput,
) -> Result<Response, AppError> {
    let scope = Scope {
        actor_id: ACTOR,
        key,
    };
    let hash =
        idempotency::request_hash(operation, &input).map_err(|e| AppError::Internal(e.into()))?;
    let mut tx = db.begin().await.map_err(|e| AppError::Internal(e.into()))?;
    match idempotency::claim(&mut tx, &scope, &hash)
        .await
        .map_err(|e| AppError::Internal(e.into()))?
    {
        Claim::New => {}
        Claim::Replay { status, body } => {
            let status = StatusCode::from_u16(status).map_err(|e| AppError::Internal(e.into()))?;
            return Ok((status, Json(body)).into_response());
        }
        Claim::Reused => return Err(AppError::IdempotencyKeyReused),
        Claim::InProgress => return Err(AppError::IdempotencyInProgress),
    }
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO effects (id, operation, amount) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(operation)
        .bind(input.amount)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    let body = json!({ "id": id, "amount": input.amount });
    idempotency::complete(&mut tx, &scope, StatusCode::CREATED.as_u16(), &body)
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    tx.commit()
        .await
        .map_err(|e| AppError::Internal(e.into()))?;
    Ok((StatusCode::CREATED, Json(body)).into_response())
}

async fn setup(pool: &PgPool) -> Router {
    sqlx::query(
        "CREATE TABLE effects (id UUID PRIMARY KEY, operation TEXT NOT NULL, amount BIGINT NOT NULL)",
    )
    .execute(pool)
    .await
    .unwrap();
    Router::new()
        .route("/pay", post(pay))
        .route("/refund", post(refund))
        .with_state(pool.clone())
}

fn request(uri: &str, key: Option<&str>, body: &Value) -> Request<Body> {
    let mut builder = Request::post(uri).header("content-type", "application/json");
    if let Some(key) = key {
        builder = builder.header("idempotency-key", key);
    }
    builder.body(Body::from(body.to_string())).unwrap()
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn effect_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM effects")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn missing_or_invalid_key_is_bad_request(pool: PgPool) {
    let app = setup(&pool).await;
    let body = json!({ "amount": 100 });

    for key in [None, Some("not-a-uuid"), Some("")] {
        let (status, json) = send(&app, request("/pay", key, &body)).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{key:?}");
        assert_eq!(json["code"], "bad_request");
        assert!(!json["message"].as_str().unwrap().contains("not-a-uuid"));
    }
    assert_eq!(effect_count(&pool).await, 0);
}

#[sqlx::test]
async fn replay_returns_the_stored_status_and_body_without_a_second_effect(pool: PgPool) {
    let app = setup(&pool).await;
    let key = Uuid::now_v7().to_string();
    let body = json!({ "amount": 100 });

    let first = send(&app, request("/pay", Some(&key), &body)).await;
    let second = send(&app, request("/pay", Some(&key), &body)).await;

    assert_eq!(first.0, StatusCode::CREATED);
    assert_eq!(second, first);
    assert_eq!(effect_count(&pool).await, 1);
}

#[sqlx::test]
async fn same_key_with_another_body_is_rejected(pool: PgPool) {
    let app = setup(&pool).await;
    let key = Uuid::now_v7().to_string();

    send(&app, request("/pay", Some(&key), &json!({ "amount": 100 }))).await;
    let (status, json) = send(&app, request("/pay", Some(&key), &json!({ "amount": 999 }))).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json["code"], "idempotency_key_reused");
    assert_eq!(effect_count(&pool).await, 1);
}

/// N11: the fingerprint covers the operation, so a key cannot replay another operation's response.
#[sqlx::test]
async fn same_key_and_body_on_another_operation_is_rejected(pool: PgPool) {
    let app = setup(&pool).await;
    let key = Uuid::now_v7().to_string();
    let body = json!({ "amount": 100 });

    send(&app, request("/pay", Some(&key), &body)).await;
    let (status, json) = send(&app, request("/refund", Some(&key), &body)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json["code"], "idempotency_key_reused");
    assert_eq!(effect_count(&pool).await, 1);
}

/// T07: ten parallel submits of one key give exactly one effect. Every other response is the
/// replay of the first or 409 `idempotency_in_progress`.
#[sqlx::test]
async fn parallel_submits_with_one_key_give_one_effect(pool: PgPool) {
    let app = setup(&pool).await;
    let key = Uuid::now_v7().to_string();
    let body = json!({ "amount": 100 });

    let results =
        futures::future::join_all((0..10).map(|_| send(&app, request("/pay", Some(&key), &body))))
            .await;

    assert_eq!(effect_count(&pool).await, 1);
    let created: Vec<_> = results
        .iter()
        .filter(|(status, _)| *status == StatusCode::CREATED)
        .collect();
    assert!(!created.is_empty());
    assert!(
        created.windows(2).all(|w| w[0].1 == w[1].1),
        "replays differ"
    );
    for (status, json) in &results {
        assert!(
            *status == StatusCode::CREATED
                || (*status == StatusCode::CONFLICT && json["code"] == "idempotency_in_progress"),
            "{status} {json}"
        );
    }
}
