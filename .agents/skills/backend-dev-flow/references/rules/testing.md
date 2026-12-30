# Rules T — Tests

How-to details (helpers, fixtures, commands) live in the `backend-testing` skill.

## T01 — Service coverage

For each `pub` service method, write tests for:
- the success path, asserting the returned data and the persisted state;
- every `XxxError` variant the method can return;
- the audit entry for mutations (S02): one row with the expected action and entity id.

## T02 — HTTP coverage

For each endpoint, at least:
- one success request asserting status and response shape;
- for protected endpoints: no token → 401, token without the permission (and
  `is_system = false`) → 403. A system-actor token bypasses permissions, so it can never
  prove a 403 test. An authenticated-only endpoint (S01 exception) checks no permission. It
  has the 401 test and an own-row scope test (another user's id → 404). It has no 403 test;
- one validation or business error asserting the status and `code`.

## T03 — Bug fix starts red

Write a test that reproduces the bug and watch it fail for the right reason. Then fix.
A test that was never red does not prove the fix.

## T04 — Real database

`#[sqlx::test]` gives each test a fresh database with all migrations applied. SQL,
constraints, and transactions are tested for real. Mocking the database tests the mock.

## T05 — Never game the gate

Do not use `#[ignore]`, delete or weaken assertions, add `#[expect]` for a real problem, or
lower lint levels to get green. If a test is wrong, fix the test and explain why in the
commit message.

## T06 — Readable, independent tests

- Name: behavior sentence (`cancel_paid_order_is_rejected`).
- Arrange / act / assert, separated by blank lines.
- Assert the specific variant: `matches!(err, OrderError::InvalidTransition { .. })`, not `is_err()`.
- Create the data a test needs inside the test. Shared fixtures only for reference data.
- No dependence on execution order, wall-clock time, or row order without `ORDER BY`.

## Integrity tests (T07–T12)

T01–T06 prove that one request does the right thing. T07–T11 prove that the wrong request,
the repeated request, and the parallel request cannot cheat. These tests run at the service
level with `#[sqlx::test]` and a test actor. They do not wait for the auth decision.
HTTP-level versions follow when `TokenCodec` issues test tokens.

## T07 — Concurrency tests

**Why.** A race is invisible in a sequential test. Two operators who take the last seat at the
same moment pass every single-request test and still oversell.

**Pattern.** Start N ≥ 10 calls at once on a cloned service and assert the invariant, not
only the count of `Ok`.

```rust
#[sqlx::test]
async fn parallel_sales_of_last_vial_sell_exactly_once(pool: PgPool) {
    let svc = SaleService::new(pool.clone());
    let fx = fixtures::package_with_quota(&pool, 1).await;
    let package_id = fx.package_id;

    let calls = (0..10).map(|_| {
        let svc = svc.clone();
        let actor = fx.operator.clone();
        async move { svc.sell(&actor, package_id, 1).await }
    });
    let results = futures::future::join_all(calls).await;

    let ok = results.iter().filter(|r| r.is_ok()).count();
    let rejected = results
        .iter()
        .filter(|r| matches!(r, Err(SaleError::InsufficientQuota(_))))
        .count();
    assert_eq!((ok, rejected), (1, 9));
    assert_eq!(fixtures::quota_of(&pool, package_id).await, 0);
    assert_eq!(fixtures::count_movements(&pool, package_id).await, 1);
}
```

- `#[sqlx::test]` runs on a current-thread runtime with a pool of at most 5 connections
  (checked in the sqlx 0.9 source). The calls still overlap in Postgres: while one waits on
  the network, the next sends its statement. Extra calls wait for a free connection.
- A service method must not hold one connection and wait for a second. With 10 parallel calls
  and 5 connections, that deadlocks the test.
- Assert the database state after the calls: final quota, balance, row counts, audit rows.
- Typical cases: last unit of quota, void or approve twice, refund above paid, two
  admissions, two invoices that get the same number.

## T08 — Idempotency tests

**Why.** S11 only helps if a retry really returns the first result and creates nothing.

```rust
#[sqlx::test]
async fn retried_payment_with_same_key_records_one_payment(pool: PgPool) {
    let svc = PaymentService::new(pool.clone());
    let fx = fixtures::open_invoice(&pool, 250_000).await;
    let key = Uuid::now_v7();

    let first = svc.record(&fx.operator, key, fx.payment(250_000)).await.unwrap();
    let second = svc.record(&fx.operator, key, fx.payment(250_000)).await.unwrap();

    assert_eq!(serde_json::to_value(&first).unwrap(), serde_json::to_value(&second).unwrap());
    assert_eq!(fixtures::count_payments(&pool, fx.invoice_id).await, 1);
}

#[sqlx::test]
async fn same_key_with_different_amount_is_rejected(pool: PgPool) {
    let svc = PaymentService::new(pool.clone());
    let fx = fixtures::open_invoice(&pool, 250_000).await;
    let key = Uuid::now_v7();
    svc.record(&fx.operator, key, fx.payment(250_000)).await.unwrap();

    let err = svc.record(&fx.operator, key, fx.payment(100_000)).await.unwrap_err();

    assert!(matches!(err, PaymentError::IdempotencyKeyReused));
}
```

Also write the parallel case: 10 calls with one key through `join_all` → one payment row; the
others return the replayed response or `IdempotencyInProgress`. Compare responses as JSON, so
the DTO needs no `PartialEq` (`backend-testing/references/integrity.md` → Idempotency).

## T09 — Statement-count tests (N+1 guard)

**Why.** An N+1 hides behind a helper (`load_owner(row)` inside `map`). A list of 20 rows
runs 21 statements, and a list of 100 runs 101. Review misses it; a count does not.

**Pattern.** Count the statements of one call with 1 row and with 20 rows. The two counts are
equal.

The helper `count_queries` lives in `crates/platform/src/test_support.rs`. Its limits are in
`backend-testing/references/integrity.md`. An earlier scoped-subscriber version returned 0 in
about half of the parallel runs.

```rust
#[sqlx::test]
async fn invoice_list_statement_count_does_not_grow_with_rows(pool: PgPool) {
    let svc = InvoiceService::new(pool.clone());
    let fx = fixtures::tenant(&pool).await;
    fixtures::invoices(&pool, fx.tenant_id, 1).await;
    let (_, one) = count_queries(svc.list(&fx.actor, ListQuery::default())).await;

    fixtures::invoices(&pool, fx.tenant_id, 19).await;
    let (page, twenty) = count_queries(svc.list(&fx.actor, ListQuery::default())).await;

    assert_eq!(page.unwrap().items.len(), 20);
    assert!(one > 0, "no statements counted: is statement logging off?");
    assert_eq!(one, twenty);
}
```

- `COMMIT` and `ROLLBACK` count; `BEGIN` does not. Compare 1 row with 20 rows; do not assert
  an absolute number unless the test says why.
- Assert `one > 0`: a pool built with `log_statements(LevelFilter::Off)` counts 0 for both and
  passes falsely.
- Warm up the connection with one call before you count (`integrity.md`).

## T10 — Tenant isolation tests

**Why.** One forgotten `AND tenant_id = $1` exposes every Tenant's participants and scores to
every other Tenant. The two-Tenant test finds it.

```rust
#[sqlx::test]
async fn invoice_of_other_tenant_is_invisible(pool: PgPool) {
    let svc = InvoiceService::new(pool.clone());
    let a = fixtures::tenant(&pool).await;
    let b = fixtures::tenant(&pool).await;
    let invoice = fixtures::invoice(&pool, a.tenant_id).await;

    let detail = svc.get(&b.actor, invoice.id).await;
    let list = svc.list(&b.actor, ListQuery::default()).await.unwrap();

    assert!(matches!(detail, Err(InvoiceError::NotFound(_))));
    assert!(list.items.iter().all(|i| i.id != invoice.id));
}
```

Cover detail, list, update, delete, and every domain action of the module. An actor of
Tenant B with a system-wide permission still gets 404 (S09). A `system` actor is not a
Tenant actor and cannot prove isolation.

## T11 — Abuse-case tests

**Why.** The abuse cases in the module README are the fraud paths someone thought of during
design. Without a test, each one is only a promise.

**Pattern.** One test per row of `docs/modules/<module>/README.md` → Abuse cases. The test
name says the abuse and the expected refusal.

| Abuse case (README row) | Test name |
|---|---|
| Client sends `unit_price` | `create_invoice_with_client_price_is_rejected` (S10) |
| Quantity `-5` or `i64::MAX` | `negative_quantity_is_rejected`, `huge_quantity_overflows_to_error` (S12) |
| 100% discount without override permission | `discount_above_limit_without_override_is_forbidden` (S14) |
| Edit of a paid invoice | `paid_invoice_cannot_be_edited` (S13) |
| Replayed payment webhook | `replayed_webhook_event_has_no_effect` (S16) |
| Refund approved by its requester | `refund_cannot_be_approved_by_requester` (S14) |

A new abuse case found in a review goes into the README table first, then into a test.

## T12 — k6 in two tiers

**Why.** Latency numbers from a debug build on a shared laptop with local Postgres mean
nothing. Correctness under parallel HTTP load does mean something, in every environment.

**Pattern.** The full guide is `docs/testing/k6.md`.

| Tier | Folder | Where | Asserts |
|---|---|---|---|
| Correctness | `tests/k6/correctness/` | Dev or CI, after the user says yes (it writes to the dev DB) | Status codes, body invariants, `checks: ['rate==1']`, a success `Counter` such as `successes: ['count==1']`, then the database invariant. No latency thresholds |
| Performance | `tests/k6/perf/` | VPS or staging only, release build, its own database | `http_req_duration` p95/p99, `http_req_failed`, a baseline per release |

- Rust tests (T07, T08) stay the primary, deterministic guard. k6 adds the full HTTP stack:
  extractors, middleware, the pool under real parallel sockets.
- Scenarios that need an authenticated actor are blocked until the auth decision.
- Never run k6 against production without the user's written approval.
