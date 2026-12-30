# Template 06 — Tests

Helpers (`TestApp`, request builders) are in `../../backend-testing/references/http-helpers.md`.
Integrity helpers (`count_queries`, `TENANT_A`, `TENANT_B`, the two-Tenant fixture) are in
`../../backend-testing/references/integrity.md`.

`event_packages` is a global example table without `tenant_id`. A Tenant-owned module adds `tenant_id`
to the table and to every query (S09), and adds the T10 test below.

## `src/modules/event_packages/tests.rs` — service + repository against real Postgres

```rust
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    dto::{ListEventPackagesQuery, EventPackageRequest},
    error::EventPackageError,
    service::EventPackageService,
};
use crate::{platform::auth::Actor, test_support::count_queries};

fn request(code: &str) -> EventPackageRequest {
    EventPackageRequest { code: code.into(), name: "Eau de Parfum 50ml".into(), price: 250_000 }
}

#[sqlx::test]
async fn create_then_get_returns_same_package(pool: PgPool) {
    let svc = EventPackageService::new(pool);
    let actor = Actor::system();

    let created = svc.create(&actor, request("EDP-001")).await.unwrap();
    let fetched = svc.get(created.id).await.unwrap();

    assert_eq!(fetched.code, "EDP-001");
    assert_eq!(fetched.price, 250_000);
}

#[sqlx::test]
async fn create_with_duplicate_code_is_rejected(pool: PgPool) {
    let svc = EventPackageService::new(pool);
    let actor = Actor::system();
    svc.create(&actor, request("EDP-001")).await.unwrap();

    let err = svc.create(&actor, request("EDP-001")).await.unwrap_err();

    assert!(matches!(err, EventPackageError::DuplicateCode(code) if code == "EDP-001"));
}

#[sqlx::test]
async fn code_of_deleted_package_can_be_reused(pool: PgPool) {
    let svc = EventPackageService::new(pool);
    let actor = Actor::system();
    let old = svc.create(&actor, request("EDP-001")).await.unwrap();
    svc.delete(&actor, old.id).await.unwrap();

    let new = svc.create(&actor, request("EDP-001")).await.unwrap();

    assert_ne!(new.id, old.id);
}

#[sqlx::test]
async fn deleted_package_is_not_found(pool: PgPool) {
    let svc = EventPackageService::new(pool);
    let actor = Actor::system();
    let package = svc.create(&actor, request("EDP-001")).await.unwrap();

    svc.delete(&actor, package.id).await.unwrap();

    assert!(matches!(svc.get(package.id).await, Err(EventPackageError::NotFound(_))));
}

#[sqlx::test]
async fn delete_missing_package_returns_not_found(pool: PgPool) {
    let svc = EventPackageService::new(pool);

    let err = svc.delete(&Actor::system(), Uuid::now_v7()).await.unwrap_err();

    assert!(matches!(err, EventPackageError::NotFound(_)));
}

#[sqlx::test]
async fn mutations_write_audit_entries(pool: PgPool) {
    let svc = EventPackageService::new(pool.clone());
    let actor = Actor::system();
    let package = svc.create(&actor, request("EDP-001")).await.unwrap();
    svc.replace(&actor, package.id, request("EDP-002")).await.unwrap();

    svc.delete(&actor, package.id).await.unwrap();

    let actions: Vec<String> = sqlx::query_scalar!(
        "SELECT action FROM audit_logs WHERE entity_id = $1 ORDER BY created_at",
        package.id,
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(actions, ["event_packages.create", "event_packages.update", "event_packages.delete"]);
}

// T09: an N+1 makes the 20-row count larger than the 1-row count (D09).
#[sqlx::test]
async fn list_runs_same_statement_count_for_1_and_20_rows(pool: PgPool) {
    let svc = EventPackageService::new(pool);
    let actor = Actor::system();
    let page = || ListEventPackagesQuery { limit: Some(50), sort: None, cursor: None };
    svc.create(&actor, request("EDP-000")).await.unwrap();
    svc.list(page()).await.unwrap(); // warm-up: connection and statement cache

    let (_, one_row) = count_queries(svc.list(page())).await;
    for i in 1..20 {
        svc.create(&actor, request(&format!("EDP-{i:03}"))).await.unwrap();
    }
    let (listed, twenty_rows) = count_queries(svc.list(page())).await;

    assert_eq!(listed.unwrap().items.len(), 20);
    assert_eq!(one_row, twenty_rows);
}
```

### Tenant-owned module — add the T10 test

`event_packages` has no `tenant_id`, so this block does not compile against the template above. In a
Tenant-owned module, `get`, `list`, and every mutation take the actor and filter by its Tenant.

```rust
use crate::{
    crate::permission::Permission,
    test_support::{TENANT_A, TENANT_B},
};

fn staff(tenant_id: Uuid, permissions: &[Permission]) -> Actor {
    Actor::for_tenant(Uuid::now_v7(), tenant_id, permissions.iter().copied()) // [Likely]
}

#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn package_of_other_tenant_is_not_found(pool: PgPool) {
    let svc = EventPackageService::new(pool);
    let a = staff(TENANT_A, &[Permission::EventPackagesRead, Permission::EventPackagesWrite]);
    let b = staff(TENANT_B, &[Permission::EventPackagesRead, Permission::EventPackagesWrite]);
    let package = svc.create(&a, request("EDP-001")).await.unwrap();

    let detail = svc.get(&b, package.id).await;
    let listed = svc.list(&b, ListEventPackagesQuery { limit: Some(50), sort: None, cursor: None }).await.unwrap();

    assert!(matches!(detail, Err(EventPackageError::NotFound(_))));
    assert!(listed.items.iter().all(|p| p.id != package.id));
}
```

### List sort keys

The list query uses `QueryBuilder`, which the compiler does not check. Page through at least
two pages for every sort key in both directions, with equal sort values in the data. Assert
that every row comes back once and in order (`platform::pagination` tests show the loop).

### Modules that move money or quota, or change a status

Add these tests too. The code is in `../../backend-testing/references/integrity.md`.

- **T07:** N ≥ 10 parallel calls with `futures::future::join_all`. Assert exactly one success
  and the invariant read from the database (no oversell, final balance).
- **T08:** for every POST with an `Idempotency-Key` (S11): replay, reused key with another
  body, the same key and body on another operation, and parallel calls with one key. Count
  the side effects. `apps/core-api/tests/it/idempotency.rs` shows the shape against `platform::idempotency`.
- **T11:** one test per row of the module's Abuse cases table.

Write them as service tests. Their HTTP form uses `app.admin_token(..)`.

## `apps/core-api/tests/it/<feature>.rs` — routing, auth, validation, status codes

Use `app.admin_token(email, false, &[key])` for a non-system actor with exact keys: it inserts a real
session and issues a real token (`backend-testing` → `references/http-helpers.md`). Write the 401, 403,
success, and one 4xx test for each endpoint; an authenticated-only endpoint (S01 exception) has no
403 test and tests own-row scope instead. Never add `#[ignore]` (T05).

```rust
// Register it in tests/it/main.rs: `mod event_packages;`
use crate::common;

use core_crate::permission::Permission;
use axum::http::StatusCode;
use common::TestApp;
use serde_json::json;
use sqlx::PgPool;

const URL: &str = "/admin/event-packages";

fn body() -> serde_json::Value {
    json!({ "code": "EDP-001", "name": "Eau de Parfum 50ml", "price": 250000 })
}

#[sqlx::test]
async fn create_returns_201_then_409_for_duplicate_code(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = app.admin_token("user@example.com", false, &[Permission::EventPackagesWrite.key()]).await;

    let res = app.post_json(URL, Some(&token), &body()).await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let res = app.post_json(URL, Some(&token), &body()).await;
    assert_eq!(res.status(), StatusCode::CONFLICT);
    assert_eq!(common::body_json(res).await["code"], "conflict");
}

#[sqlx::test]
async fn create_without_token_returns_401(pool: PgPool) {
    let app = TestApp::new(pool).await;

    let res = app.post_json(URL, None, &body()).await;

    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn create_without_write_permission_returns_403(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = app.admin_token("user@example.com", false, &[Permission::EventPackagesRead.key()]).await; // non-system actor (T02)

    let res = app.post_json(URL, Some(&token), &body()).await;

    assert_eq!(res.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn create_with_invalid_body_returns_422_with_field_details(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = app.admin_token("user@example.com", false, &[Permission::EventPackagesWrite.key()]).await;

    let res = app.post_json(URL, Some(&token), &json!({ "code": "", "name": "X", "price": -1 })).await;

    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let err = common::body_json(res).await;
    assert_eq!(err["code"], "validation_failed");
    let details = err["details"].as_array().expect("details is a list");
    assert!(details.iter().any(|d| d["path"] == "code"));
    // The submitted value never comes back (H05).
    assert!(details.iter().all(|d| d.get("params").is_none()));
}

#[sqlx::test]
async fn create_with_unknown_field_returns_400(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = app.admin_token("user@example.com", false, &[Permission::EventPackagesWrite.key()]).await;
    let mut payload = body();
    payload["discount"] = json!(10);

    let res = app.post_json(URL, Some(&token), &payload).await;

    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}
```
