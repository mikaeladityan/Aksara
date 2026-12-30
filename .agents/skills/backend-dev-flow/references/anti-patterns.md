# Anti-Patterns (and What to Do Instead)

Many habits from TS/NestJS look tidy but add noise, compile time, and bugs in Rust. Use this
list when writing or reviewing code. The rule ID points to the full reason.

| Anti-pattern | Why it hurts | Do this | Rule |
|---|---|---|---|
| `trait XxxRepository` + one `impl` for every repo/service | Generics or `dyn` spread to handlers and state; async traits need boxing | Concrete structs and free functions | A07 |
| Mocking the database | Tests pass while SQL is wrong | `#[sqlx::test]` with real Postgres | T04 |
| DI container, `static`/`OnceLock` services or pool | Hidden dependencies, hard to test | `AppState` + `FromRef`, wiring in `AppState::new` | A06 |
| `Arc<Mutex<PgPool>>`, `Arc<XxxService>` | Pool and services are already cheap `Arc` handles; the mutex adds contention | `#[derive(Clone)]` service stored directly in state | A06 |
| `unwrap()`/`expect()` in handlers, services, repositories | A panic drops the request with no useful response | `?` and a module error variant | G01 |
| `impl From<sqlx::Error> for AppError` | Every DB error becomes 500; a duplicate becomes a "crash" | Map in the module error (`DuplicateCode` → 409) | E02, E03 |
| `SELECT` to check, then `INSERT` | Race between the two statements (TOCTOU) | Insert and map the unique violation | E03 |
| Returning `Json<Model>` | Internal columns leak; contract tied to the table | DTO from `dto.rs` | H04 |
| SQL against another module's table | Module boundary disappears | Call the owner's service | A02 |
| Business logic in the handler | Cannot test without HTTP; duplicated across endpoints | Handler: extract → require → service → respond | A04 |
| `f64` for money | Rounding errors | `i64` minor units, or `Decimal` | D07 |
| `String` for status or kind | Typos compile | Rust enum + Postgres enum | G12 |
| `format!` into SQL | SQL injection | `query!` parameters or `QueryBuilder::push_bind` | D04 |
| `read quota → compute → write quota` | Lost updates under concurrency | `UPDATE ... SET quota = quota - $1 WHERE quota >= $1` | D08 |
| `await` inside a loop over rows | N+1 queries | `= ANY($1)` / `UNNEST` batch | D09 |
| `deleted_at` with full indexes and no retention | Indexes and scans carry dead rows forever | Partial indexes, archive table, purge job | D11 |
| Crates per layer (`domain`, `db`, `http`) | One feature spread across three crates | Modules per feature; split per feature later | A01 |
| Splitting into crates early | `Cargo.toml` and visibility overhead with no gain | One `api` crate until there is a concrete reason | `crate-split.md` |
| `#[allow(clippy::...)]` to quiet a warning | The problem stays | Fix it, or `#[expect(.., reason = "...")]` | G05 |
| `tokio::spawn` for work that must succeed | Lost on restart, errors invisible | Outbox + worker | C03 |
| `.clone()` chains to calm the borrow checker | Hidden allocations, design smell | Borrow or move; restructure scopes | G07 |
| `utils.rs` / `helpers.rs` inside a module | Grab bag that grows forever | Named private functions in the file that uses them; `crates/platform/` when 2+ modules need it | A01 |
| Authorization only on the parent router | Sub-routes (`/export`, `/{id}/status`) slip through | `actor.require(..)` in every protected handler | S01 |
| Storing `unit_price`, `total`, `discount`, or `status` sent by the client | The client sets its own price; a 250,000 vaccine sells for 1,000 | Request carries ids and quantities; the service loads prices and computes totals | S10 |
| Read status or quota, decide in Rust, write in a later statement | Two operators both pass the check; double void, oversold last seat | One conditional `UPDATE ... AND status = $expected` + `rows_affected`, or `FOR UPDATE` in one transaction | D12, D14 |
| Idempotency only in the frontend (disabled button, one key in the form) | A retry, a second tab, or a script still records two payments | `Idempotency-Key` stored with the effect in the same transaction | S11 |
| Invariant checked only in the service ("number is free", "no open stay") | Parallel requests both pass the check | `UNIQUE`, partial `UNIQUE`, or `CHECK` in the table, mapped to a variant | D13, E03 |
| Marking a payment paid from a webhook body or a browser redirect without checks | A forged or replayed callback pays an invoice | HMAC constant-time verify, timestamp window, unique event id, re-read from the provider | S16 |
| `UPDATE`/`DELETE` on a posted invoice, payment, or quota movement | History changes after the day closes; cash and quota gaps disappear | Reversal entry that references the original; revoke UPDATE/DELETE | S13 |
| `tenant_id` from the path, query, or body | Any Staff reads or writes another Tenant's data | Tenant from the actor; `WHERE tenant_id = $n` in every query | S09 |
| N+1 hidden behind a helper (`load_owner(row)` in `map` or a `for` loop) | A 100-row page runs 101 statements; a DoS vector | Batch load with `= ANY($1)`; the `count_queries` test keeps 1 row = 20 rows | D09, T09 |
