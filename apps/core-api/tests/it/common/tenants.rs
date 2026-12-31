// Helpers for the HTTP tests of the Lembaga. clippy's allow-unwrap-in-tests covers #[test] fns, not these.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed step must abort the test"
)]

use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{ADMIN_PASSWORD, PORTAL_BFF_SECRET, TestApp, body_json};

pub const EXPECTED: &str = "x-expected-tenant";

pub async fn call(
    app: &TestApp,
    (method, uri): (Method, &str),
    token: &str,
    headers: &[(&str, String)],
    body: Option<&Value>,
) -> Response {
    let mut request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    let body = match body {
        Some(body) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };
    app.send(request.body(body).unwrap()).await
}

/// A request of a tenant route: it sends the Lembaga that the page shows.
pub async fn in_tenant(
    app: &TestApp,
    request: (Method, &str),
    token: &str,
    tenant: Uuid,
    body: Option<&Value>,
) -> Response {
    let headers = [(EXPECTED, tenant.to_string())];
    call(app, request, token, &headers, body).await
}

pub fn new_tenant(name: &str) -> Value {
    json!({ "name": name, "kind": "course", "city_code": "35.78" })
}

pub async fn create_with_key(app: &TestApp, token: &str, key: Uuid, body: &Value) -> Response {
    let headers = [("idempotency-key", key.to_string())];
    call(
        app,
        (Method::POST, "/portal/tenants"),
        token,
        &headers,
        Some(body),
    )
    .await
}

pub async fn create(app: &TestApp, token: &str, name: &str) -> Uuid {
    let response = create_with_key(app, token, Uuid::now_v7(), &new_tenant(name)).await;
    assert_eq!(response.status(), StatusCode::CREATED, "create {name}");
    id_of(&body_json(response).await["id"]).unwrap()
}

pub fn id_of(value: &Value) -> Option<Uuid> {
    value.as_str().and_then(|text| Uuid::parse_str(text).ok())
}

/// A Portal account with a live session.
pub async fn account(app: &TestApp, email: &str) -> (Uuid, String) {
    let id = app.seed_portal_account(email, true).await;
    (id, app.portal_token(id).await)
}

pub async fn switch(app: &TestApp, token: &str, tenant: Uuid) -> Response {
    let body = json!({ "tenant_id": tenant });
    app.put_json("/portal/me/active-tenant", Some(token), &body)
        .await
}

/// A real sign-in: `portal_token` inserts a session without the steps of a login.
pub async fn sign_in(app: &TestApp, email: &str) -> String {
    let body = json!({ "email": email, "password": ADMIN_PASSWORD });
    let request = Request::post("/portal/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-bff-secret", PORTAL_BFF_SECRET)
        .header("x-client-ip", "203.0.113.9")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.send(request).await;
    assert_eq!(response.status(), StatusCode::OK);
    body_json(response).await["token"]
        .as_str()
        .unwrap()
        .to_owned()
}

pub async fn my_tenants(app: &TestApp, token: &str) -> Value {
    let response = app.get("/portal/me/tenants", Some(token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    body_json(response).await
}

pub async fn expect_code(response: Response, status: StatusCode, code: &str) {
    assert_eq!(response.status(), status);
    assert_eq!(body_json(response).await["code"], code);
}

/// A member with `roles`, seeded without an invitation. A Pemilik takes a free seat.
pub async fn seed_member(pool: &PgPool, tenant: Uuid, account: Uuid, roles: &[&str]) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO portal_members (tenant_id, id, account_id, roles, owner_slot)
         VALUES ($1, $2, $3, $4, CASE WHEN 'owner' = ANY ($4::text[]) THEN
             (SELECT min(slot) FROM generate_series(1, 3) slot
               WHERE slot NOT IN (SELECT owner_slot FROM portal_members
                                   WHERE account_id = $3 AND owner_slot IS NOT NULL)) END)",
    )
    .bind(tenant)
    .bind(id)
    .bind(account)
    .bind(roles)
    .execute(pool)
    .await
    .unwrap();
    id
}

pub async fn close(pool: &PgPool, tenant: Uuid) {
    sqlx::query("UPDATE tenants SET closed_at = now() WHERE id = $1")
        .bind(tenant)
        .execute(pool)
        .await
        .unwrap();
}

/// Waits until another statement of this database waits for a lock.
pub async fn wait_for_a_blocked_statement(pool: &PgPool) {
    wait_for_blocked_statements(pool, 1).await;
}

/// Waits until `n` statements of this database wait for a lock.
pub async fn wait_for_blocked_statements(pool: &PgPool, n: i64) {
    let waiting = "SELECT count(*) FROM pg_stat_activity
                    WHERE wait_event_type = 'Lock' AND datname = current_database()";
    while sqlx::query_scalar::<_, i64>(waiting)
        .fetch_one(pool)
        .await
        .unwrap()
        < n
    {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}

/// Call it right before counted requests. A session older than one minute adds one write of
/// `last_seen_at` to its first request, so a slow seed would change a statement count (T09).
pub async fn refresh_sessions(pool: &PgPool) {
    sqlx::query("UPDATE portal_sessions SET last_seen_at = now()")
        .execute(pool)
        .await
        .unwrap();
}
