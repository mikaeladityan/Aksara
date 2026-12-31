# Integrity Tests — Races, Idempotency, N+1, Tenant Isolation, Abuse Cases

Rules: T07–T11 (`../../backend-dev-flow/references/rules.md`). They prove the fraud and integrity
rules S09–S14 and D12–D14. The request matrix is in `docs/testing/api-integration.md`.

## Service level and HTTP level

A real token exists: `TestApp::admin_token(..)` inserts a session and issues it
(`references/http-helpers.md`). Write each integrity case at the service level first, then add the
HTTP form.

- **Service level:** write T07–T11 as module tests (`src/modules/<feature>/tests.rs`). Call the
  service with a test actor on a `#[sqlx::test]` pool.
- **Status codes:** prove the 409 and 422 mapping with `AppError::from(err).into_response()`
  (see "Error mapping without HTTP"). This needs no token.
- **HTTP level:** add the HTTP form of each case to `apps/core-api/tests/it/<feature>.rs`.
  Keep the service tests. They stay the deterministic guard.

Example names (`SeatService`, `PaymentService`, `InvoiceService`, their DTOs, error
variants, and seed helpers such as `issue_invoice`) are illustrative. Use the names of your module.

## Shared helpers — `crates/platform/src/test_support.rs`

Module tests and `tests/it` import `platform::test_support::count_queries` and the pools from there. A
Tenant fixture does not exist yet: the Tenant module adds it (below).

Why it works, and its limits:

- [Certain] The first version used a scoped subscriber (`fut.with_subscriber(..)`). It returned
  0 in about half of the parallel runs. A callsite first hit on a
  thread with no subscriber caches `Interest::never` for every thread, so sqlx skips the event.
  The global subscriber always wants `sqlx::query`, and the task-local counter scopes the count.
  0 failures in 15 parallel runs.
- [Certain] sqlx 0.9 creates one `QueryLogger` per statement in `PgConnection::run`. Its drop
  emits one event with target `sqlx::query` at `DEBUG` (`LogSettings::default`), and only when
  a subscriber enables that target and level.
- [Certain] `set_global_default` fails when another global subscriber exists. `install_counter`
  then panics on purpose: a silent 0 would make every comparison pass (0 == 0). Do not install
  a global subscriber in other tests.
- [Certain] `#[sqlx::test]` runs the test on a Tokio current-thread runtime. sqlx runs each
  statement inside the polled future, so the task-local value is visible. A statement in a
  `tokio::spawn`ed task is not counted.
- [Certain] `COMMIT` and `ROLLBACK` go through `execute` and count. `BEGIN` and the pool's
  ping do not. Compare counts; do not hard-code a count for a method with a transaction.
- [Certain] The first use of a connection can add statements: type lookups for custom types
  (`raw_sql` in `resolve.rs`). Call the method once before you count (warm-up).
- [Likely] The test pool closes a connection after 1 s idle. A pause between the two
  measurements can then repeat the type lookups for Postgres enums. Keep the seed and both
  measurements in one quick sequence.
- Self-test: the tests at the end of `test_support.rs`.

## Two-Tenant fixture (T10)

Planned: `apps/core-api/tests/fixtures/two_tenants.sql`, together with the constants `TENANT_A` and
`TENANT_B` in `test_support.rs`. The first Tenant-owned module writes both. Match the columns to the
Tenant migration.

```sql
-- Two Tenants for isolation tests (T10, S09). Ids match TENANT_A / TENANT_B in platform::test_support.
INSERT INTO tenants (id, name) VALUES
    ('01900000-0000-7000-8000-00000000000a', 'SMA A'),
    ('01900000-0000-7000-8000-00000000000b', 'SMA B');
```

Load it with an explicit path. `#[sqlx::test]` reads the file with `include_str!`, relative to
the test source file:

```rust
// src/modules/<feature>/tests.rs
#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]

// apps/core-api/tests/it/<feature>_http.rs
#[sqlx::test(fixtures("../fixtures/two_tenants.sql"))] // relative to tests/it/
```

Actors: `Actor::system()` bypasses permissions and has no Tenant, so it can never prove
isolation. Build one actor per Tenant with a Tenant-aware constructor. `Actor::for_tenant` below
is [Likely]: the Tenant field of `Actor` belongs to the auth decision (`backend-auth`).

```rust
fn staff(tenant_id: Uuid, permissions: &[Permission]) -> Actor {
    Actor::for_tenant(Uuid::now_v7(), tenant_id, permissions.iter().copied())
}
```

```rust
#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn other_tenant_gets_not_found_and_empty_list(pool: PgPool) {
    let svc = ParticipantService::new(pool);
    let a = staff(TENANT_A, &[Permission::ParticipantsRead, Permission::ParticipantsWrite]);
    let b = staff(TENANT_B, &[Permission::ParticipantsRead, Permission::ParticipantsWrite]);
    let participant = svc.create(&a, participant_request("Budi")).await.unwrap();

    let detail = svc.get(&b, participant.id).await;
    let update = svc.replace(&b, participant.id, participant_request("Hacked")).await;
    let delete = svc.delete(&b, participant.id).await;
    let list = svc.list(&b, list_query()).await.unwrap();

    assert!(matches!(detail, Err(ParticipantError::NotFound(_))));
    assert!(matches!(update, Err(ParticipantError::NotFound(_))));
    assert!(matches!(delete, Err(ParticipantError::NotFound(_))));
    assert!(list.items.iter().all(|p| p.id != participant.id));
    assert_eq!(svc.get(&a, participant.id).await.unwrap().name, "Budi"); // unchanged for Tenant A
}
```

## Concurrency (T07)

Run N ≥ 10 calls at the same time with `futures::future::join_all`. Then read the database and
assert the invariant. Sequential calls never prove a race. `futures` is a dev-dependency
(`backend-dev-flow/references/dependencies.md`).

Pool size [Certain, `sqlx-postgres` 0.9 `testing/mod.rs` and `sqlx-core` `pool/inner.rs`]:

- The `PgPool` that `#[sqlx::test]` passes has `max_connections(5)`. Five transactions
  overlap, which exposes most races. N calls above 5 wait for a connection; that is fine.
- For more overlap, take `(PgPoolOptions, PgConnectOptions)` instead and set
  `max_connections`. The `#[sqlx::test]` attribute has no pool-size argument.
- Keep `max_connections` ≤ 20. The test pool borrows from a shared parent pool of 20; a larger
  value fails an `assert!` in sqlx. Parallel tests share these 20, so use 10.
- Do not hold two connections in one call (nested `acquire`). With N calls this starves the
  pool, and the test fails after the 30 s acquire timeout.
- Do not use `tokio::spawn`. The runtime is current-thread, and `join_all` already overlaps
  the IO of all futures.

```rust
use futures::future::join_all;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const PARALLEL_CALLS: usize = 20;

#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn parallel_registrations_for_the_last_seat_never_oversell(opts: PgPoolOptions, connect: PgConnectOptions) {
    let pool = opts.max_connections(10).connect_with(connect).await.unwrap();
    let svc = SeatService::new(pool.clone());
    let actor = staff(TENANT_A, &[Permission::EventsWrite]);
    let item = svc.create_event(&actor, event_request("TRYOUT-1", 1)).await.unwrap(); // seats: 1

    let calls = (0..PARALLEL_CALLS)
        .map(|_| svc.register(&actor, RegisterRequest { event_id: item.id, seats: 1 }));
    let results = join_all(calls).await;

    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert!(
        results
            .iter()
            .filter_map(|r| r.as_ref().err())
            .all(|e| matches!(e, SeatError::InsufficientQuota { .. }))
    );
    let seats_left = sqlx::query_scalar!("SELECT seats_left FROM events WHERE id = $1", item.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(seats_left, 0);
    let registrations = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM registrations WHERE event_id = $1"#,
        item.id,
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(registrations, 1);

    pool.close().await;
}
```

A state transition race has the same shape: N parallel `svc.post(&actor, invoice.id)` give
exactly one `Ok`, the rest `InvoiceError::InvalidState` (D12), and exactly one audit row.
Close a pool you built yourself; `#[sqlx::test]` closes only the pool it passed in.

## Idempotency (T08)

The service takes the `Idempotency-Key` as a `Uuid` argument (S11). The handler reads the
header; the service stores `(tenant_id, actor_id, key)`, the request hash, and the response in the
effect's transaction. The service signature and the error variants are [Likely] until the shared
idempotency store exists.

Compare responses as JSON, so the DTO needs no `PartialEq`.

```rust
fn payment(invoice_id: Uuid, amount: i64) -> PaymentRequest {
    PaymentRequest { invoice_id, amount, method: PaymentMethod::Cash }
}

async fn payment_count(pool: &PgPool, invoice_id: Uuid) -> i64 {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM payments WHERE invoice_id = $1"#,
        invoice_id,
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn same_key_twice_replays_response_and_records_one_payment(pool: PgPool) {
    let svc = PaymentService::new(pool.clone());
    let actor = staff(TENANT_A, &[Permission::PaymentsWrite]);
    let invoice = issue_invoice(&pool, &actor, 150_000).await;
    let key = Uuid::now_v7();

    let first = svc.record(&actor, key, payment(invoice.id, 150_000)).await.unwrap();
    let second = svc.record(&actor, key, payment(invoice.id, 150_000)).await.unwrap();

    assert_eq!(serde_json::to_value(&first).unwrap(), serde_json::to_value(&second).unwrap());
    assert_eq!(payment_count(&pool, invoice.id).await, 1);
}

#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn same_key_with_different_body_is_rejected(pool: PgPool) {
    let svc = PaymentService::new(pool.clone());
    let actor = staff(TENANT_A, &[Permission::PaymentsWrite]);
    let invoice = issue_invoice(&pool, &actor, 150_000).await;
    let key = Uuid::now_v7();
    svc.record(&actor, key, payment(invoice.id, 150_000)).await.unwrap();

    let err = svc.record(&actor, key, payment(invoice.id, 1)).await.unwrap_err();

    assert!(matches!(err, PaymentError::IdempotencyKeyReused)); // 422 idempotency_key_reused
    assert_eq!(payment_count(&pool, invoice.id).await, 1);
}

#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn parallel_calls_with_one_key_record_one_payment(pool: PgPool) {
    let svc = PaymentService::new(pool.clone());
    let actor = staff(TENANT_A, &[Permission::PaymentsWrite]);
    let invoice = issue_invoice(&pool, &actor, 150_000).await;
    let key = Uuid::now_v7();

    let calls = (0..10).map(|_| svc.record(&actor, key, payment(invoice.id, 150_000)));
    let results = join_all(calls).await;

    let bodies: Vec<_> = results
        .iter()
        .filter_map(|r| r.as_ref().ok())
        .map(|dto| serde_json::to_value(dto).unwrap())
        .collect();
    assert!(!bodies.is_empty());
    assert!(bodies.iter().all(|b| *b == bodies[0])); // every success is the same response
    assert!(
        results
            .iter()
            .filter_map(|r| r.as_ref().err())
            .all(|e| matches!(e, PaymentError::IdempotencyInProgress)) // 409 idempotency_in_progress
    );
    assert_eq!(payment_count(&pool, invoice.id).await, 1);
}
```

Also count the other side effects of the call: quota movements, outbox rows, audit rows. Each
must be 1.

## Statement count (T09)

Same count for 1 row and for 20 rows. A higher count for 20 rows is an N+1 (D09). Warm up first.

```rust
use platform::test_support::count_queries;

fn first_page() -> ListEventPackagesQuery {
    ListEventPackagesQuery { limit: Some(50), cursor: None }
}

#[sqlx::test]
async fn list_runs_same_statement_count_for_1_and_20_rows(pool: PgPool) {
    let svc = EventPackageService::new(pool);
    let actor = Actor::system();
    svc.create(&actor, request("code-000")).await.unwrap();
    svc.list(first_page()).await.unwrap(); // warm-up: connection, type cache, prepared statement

    let (_, one_row) = count_queries(svc.list(first_page())).await;
    for i in 1..20 {
        svc.create(&actor, request(&format!("code-{i:03}"))).await.unwrap();
    }
    let (page, twenty_rows) = count_queries(svc.list(first_page())).await;

    assert_eq!(page.unwrap().items.len(), 20);
    assert_eq!(one_row, twenty_rows);
    assert_eq!(one_row, 1); // a plain list is one SELECT; drop this line for methods with a transaction
}
```

Through the router, use `TestApp::with_one_connection`, `refresh_sessions`, and `count_statements`, which refuses another app. A new connection or a write of
`last_seen_at` adds a statement (L016).

For a detail endpoint with child rows (invoice with lines), seed 1 child, then 20 children.

## Abuse cases (T11)

Each row of `docs/modules/<module>/README.md` → Abuse cases becomes one test. Name the test in
the row's `Test` column.

### Tampered price is rejected and never used (S10)

The request DTO has no price field. `deny_unknown_fields` rejects a tampered body (400). The
service reads the price from the database.

```rust
#[test]
fn line_request_with_price_field_is_rejected() {
    let body = serde_json::json!({ "item_id": Uuid::now_v7(), "quantity": 1, "unit_price": 1 });

    let parsed = serde_json::from_value::<InvoiceLineRequest>(body);

    assert!(parsed.is_err()); // HTTP: 400 bad_request (deny_unknown_fields)
}

#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn line_total_uses_catalog_price(pool: PgPool) {
    let svc = InvoiceService::new(pool.clone());
    let actor = staff(TENANT_A, &[Permission::InvoicesWrite]);
    let item = create_item(&pool, &actor, 45_000).await; // catalog price 45 000
    let invoice = svc.create_draft(&actor, draft_request()).await.unwrap();

    let line = svc.add_line(&actor, invoice.id, InvoiceLineRequest { item_id: item.id, quantity: 2 })
        .await
        .unwrap();

    assert_eq!(line.unit_price, 45_000);
    assert_eq!(line.total, 90_000);
}
```

### Negative quantity is rejected (S12)

Validation gives 422. The table `CHECK` is the last line of defense, so the service maps a
check violation to a business error (E03).

```rust
use validator::Validate;

#[test]
fn negative_quantity_fails_validation() {
    let input = InvoiceLineRequest { item_id: Uuid::now_v7(), quantity: -1 };

    let errors = input.validate().unwrap_err();

    assert!(errors.field_errors().contains_key("quantity")); // HTTP: 422 validation_failed
}

#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn negative_quantity_that_skips_validation_is_stopped_by_the_database(pool: PgPool) {
    let svc = InvoiceService::new(pool.clone());
    let actor = staff(TENANT_A, &[Permission::InvoicesWrite]);
    let item = create_item(&pool, &actor, 45_000).await;
    let invoice = svc.create_draft(&actor, draft_request()).await.unwrap();

    let err = svc
        .add_line(&actor, invoice.id, InvoiceLineRequest { item_id: item.id, quantity: -1 })
        .await
        .unwrap_err();

    assert!(matches!(err, InvoiceError::InvalidQuantity));
}
```

### Refund above the paid amount is rejected (S12)

```rust
#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn refund_above_paid_amount_is_rejected(pool: PgPool) {
    let svc = PaymentService::new(pool.clone());
    let actor = staff(TENANT_A, &[Permission::PaymentsWrite, Permission::PaymentsRefund]);
    let invoice = issue_invoice(&pool, &actor, 100_000).await;
    let paid = svc.record(&actor, Uuid::now_v7(), payment(invoice.id, 100_000)).await.unwrap();
    let refund = RefundRequest { payment_id: paid.id, amount: 100_001, reason: "Salah input".into() };

    let err = svc.refund(&actor, Uuid::now_v7(), refund).await.unwrap_err();

    assert!(matches!(err, PaymentError::RefundExceedsPaid { .. })); // HTTP: 409
    let refunds = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!" FROM refunds WHERE payment_id = $1"#,
        paid.id,
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(refunds, 0);
}
```

### Edit of a posted invoice is rejected (S13)

```rust
#[sqlx::test(fixtures("../../../tests/fixtures/two_tenants.sql"))]
async fn posted_invoice_cannot_be_edited(pool: PgPool) {
    let svc = InvoiceService::new(pool.clone());
    let actor = staff(TENANT_A, &[Permission::InvoicesWrite, Permission::InvoicesPost]);
    let item = create_item(&pool, &actor, 45_000).await;
    let invoice = svc.create_draft(&actor, draft_request()).await.unwrap();
    svc.add_line(&actor, invoice.id, InvoiceLineRequest { item_id: item.id, quantity: 1 })
        .await
        .unwrap();
    svc.post(&actor, invoice.id).await.unwrap();

    let err = svc
        .add_line(&actor, invoice.id, InvoiceLineRequest { item_id: item.id, quantity: 5 })
        .await
        .unwrap_err();

    assert!(matches!(err, InvoiceError::InvalidState { .. })); // HTTP: 409 invalid_state (D12)
    assert_eq!(svc.get(&actor, invoice.id).await.unwrap().total, 45_000);
}
```

## Error mapping without HTTP

Prove the status of each business error now, without a token. `IntoResponse` is the same code
path the router uses.

```rust
use axum::{http::StatusCode, response::IntoResponse};

use platform::error::AppError;

#[test]
fn integrity_errors_map_to_their_status_codes() {
    let cases = [
        (AppError::from(PaymentError::RefundExceedsPaid { paid: 100, requested: 101 }), StatusCode::CONFLICT),
        (AppError::from(PaymentError::IdempotencyKeyReused), StatusCode::UNPROCESSABLE_ENTITY),
        (AppError::from(PaymentError::IdempotencyInProgress), StatusCode::CONFLICT),
        (AppError::from(InvoiceError::InvalidState { id: Uuid::nil() }), StatusCode::CONFLICT),
    ];

    for (err, status) in cases {
        assert_eq!(err.into_response().status(), status);
    }
}
```

`AppError` already maps `idempotency_key_reused`, `idempotency_in_progress`, `invalid_state`,
and `stale_version` (`crates/platform/src/error.rs`). Assert the `code` in the HTTP form.

## HTTP form (after the auth decision)

Same cases, through `TestApp`. Add the `Idempotency-Key` header with a request helper.

```rust
#[sqlx::test(fixtures("../fixtures/two_tenants.sql"))] // relative to tests/it/
async fn create_line_with_price_field_returns_400(pool: PgPool) {
    let app = TestApp::new(pool).await;
    let token = app.admin_token("user@example.com", false, &[Permission::InvoicesWrite.key()]).await; 

    let body = json!({ "item_id": Uuid::now_v7(), "quantity": 1, "unit_price": 1 });
    let res = app.post_json("/portal/invoices/00000000-0000-0000-0000-000000000000/lines", Some(&token), &body).await;

    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}
```

k6 repeats T07 and T08 over real HTTP connections (Tier 1). It never replaces these tests
(`docs/testing/k6.md`, T12).
