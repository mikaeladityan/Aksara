# Backend SOP — Rule Index

This is the binding rule catalog for `apps/core-api` and `crates/`. Every rule has an ID. Skills,
plans, and reviews cite the ID (for example "violates D04").

- **MUST** / **MUST NOT** — hard rule. A violation is a Critical review finding.
- **SHOULD** / **SHOULD NOT** — default. Deviate only with a code comment that gives the reason.
- **Enforced by** — `compiler`, `clippy` (fails `-D warnings`), `test`, `verify` (quality gate
  command), or `review` (human or agent review). Prefer rules that a tool enforces.

Read the detail file for the reasons, examples, and the correct pattern.

## G — Rust code (detail: `rules/rust-code.md`)

| ID | Rule | Enforced by |
|---|---|---|
| G01 | MUST NOT use `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, or an index that can miss (`items[5]`, `&text[..3]`) outside tests | clippy |
| G02 | MUST NOT use `unsafe` | compiler (`forbid`) |
| G03 | MUST NOT use `println!`/`eprintln!`/`dbg!`; use `tracing` | clippy |
| G04 | MUST NOT use lossy `as` casts between numeric types; use `From`/`TryFrom` | clippy (integer casts) + review (`i64 as f64`: `cast_precision_loss` is not set) |
| G05 | MUST NOT silence a lint with `#[allow]`; use `#[expect(lint, reason = "...")]`. `#[allow(.., reason)]` only where the lint fires in some build targets but not others | clippy + review |
| G06 | MUST NOT ignore a `Result` (`let _ =`, `.ok()` to discard) without a comment that says why | clippy (unused `Result`) + review (`let _ =`, `.ok()`) |
| G07 | MUST NOT `.clone()` to satisfy the borrow checker on non-`Arc` data; borrow or move | review |
| G08 | MUST take `&str`/`&[T]`/`&T` for parameters the function only reads | review |
| G09 | MUST NOT use boolean parameters for behavior switches; use an enum | review |
| G10 | MUST NOT use wildcard imports (`use x::*`), test modules and preludes included | clippy |
| G11 | SHOULD keep functions at ≤ 50 lines (clippy fails above 60) and ≤ 5 parameters; split or use a struct | clippy + review |
| G12 | MUST make illegal states unrepresentable: enums for status/kind, `Option` only for real absence | review |
| G13 | MUST format with `rustfmt` (repo `rustfmt.toml`) | verify |
| G14 | MUST write comments in English that explain **why**; `///` doc on every `pub` service method | review |
| G15 | MUST add a crate only through `[workspace.dependencies]`, with a reason in the PR; no git deps | verify (`cargo deny`) + review |
| G16 | MUST keep a source file at 500 lines or less, test code not counted. Split it inside its module folder, by responsibility | `check-backend-rules` (a shrinking list of older files) |
| G17 | MUST give ids that travel together their own types (`TenantId`, `EventId`, `ParticipantId`), from the first Tenant table on. Two swapped `Uuid` arguments compile | compiler + review |

## C — Async and concurrency (detail: `rules/rust-code.md`)

| ID | Rule | Enforced by |
|---|---|---|
| C01 | MUST NOT block inside async code (`std::fs`, `std::thread::sleep`, heavy CPU); use `tokio::fs` or `spawn_blocking` | clippy (`clippy.toml`) + review |
| C02 | MUST NOT hold a `std::sync::Mutex` guard across `.await` | clippy |
| C03 | MUST NOT fire-and-forget `tokio::spawn` for work that must succeed; use an outbox | review |
| C04 | MUST set a timeout on every outbound network call | review |
| C05 | MUST NOT use unbounded channels | clippy (`clippy.toml`) + review |
| C06 | MUST bound a long stream (SSE): a maximum life, a session check while it is open, a limit per session in each API process (ADR 0018), and an end at the stop signal. An open stream blocks the graceful shutdown | test + review |
| C07 | MUST treat every `.await` as the last line that may run: axum drops the handler when the client leaves or the timeout fires. A needed effect goes into the transaction or the outbox, never after `commit()`. A 504 means "unknown result", not "failed" | review |

## A — Architecture (detail: `rules/architecture.md`)

| ID | Rule | Enforced by |
|---|---|---|
| A01 | MUST follow the module layout, grouped by identity (`admin/`, `portal/`) or domain (ADR 0006); `mod.rs` re-exports only items other code uses | compiler (unused import) + `check-backend-rules` (`mod.rs`, no `utils.rs`) + review |
| A02 | MUST NOT access another module's repository, model, or tables; call its `XxxService` | compiler (privacy) + `check-backend-rules` (imports) + review (raw SQL on another table) |
| A03 | MUST keep module dependencies acyclic | `check-backend-rules` (cycles, ADR 0006 direction) |
| A04 | MUST keep layers: handler → service → repository; no SQL outside repository; no `axum` in service | `check-backend-rules` (SQL, `axum`) + review (handler logic) |
| A05 | MUST write repositories as free functions taking `impl PgExecutor<'_>` or `&mut PgConnection` | review |
| A06 | MUST wire dependencies only in `AppState::new`; no globals, no DI container, no `Arc<Mutex<PgPool>>` | `check-backend-rules` (globals) + review |
| A07 | MUST NOT create a trait with a single implementation; traits only for external IO with real or fake variants | review |

## E — Errors (detail: `rules/architecture.md`)

| ID | Rule | Enforced by |
|---|---|---|
| E01 | MUST define `enum XxxError` (thiserror) per module and `impl From<XxxError> for AppError` | review |
| E02 | MUST NOT add `impl From<sqlx::Error> for AppError` | review |
| E03 | MUST map constraint violations (unique, FK, check) to business error variants | test + review |
| E04 | MUST NOT return internal error text to the client; log once at the boundary | review |
| E05 | MUST use `anyhow` only in `main.rs`, `bin/`, and infra setup; never in a module signature. A shared helper returns its own `thiserror` type; the module error wraps that type, never `anyhow::Error` | review |

## D — Data and SQL (detail: `rules/data.md`)

| ID | Rule | Enforced by |
|---|---|---|
| D01 | MUST make migrations reversible, one logical change each; MUST NOT edit a merged migration | review (the revert round-trip in `backend-database`) + `check-migrations` |
| D02 | MUST index every FK and every column used in `WHERE`/`JOIN`/`ORDER BY` of a frequent query | review + `check-migrations` |
| D03 | MUST wrap two or more writes that belong together in one transaction | review |
| D04 | MUST NOT build SQL with `format!`/string concat; use `query!` or `QueryBuilder::push_bind` | compiler (sqlx 0.9) + review |
| D05 | MUST take dynamic sort columns from an enum whitelist, never from raw input | review |
| D06 | MUST keep `.sqlx/` in sync and committed | verify |
| D07 | MUST store money as `i64` minor units, time as `TIMESTAMPTZ`/`OffsetDateTime` UTC, ids as UUID v7. After a wait for a lock, stamp with `clock_timestamp()`, not `now()` (L008) | review + `check-migrations` |
| D08 | MUST update counters and quota atomically in SQL, never read-modify-write in Rust | test + review |
| D09 | MUST NOT run a query inside a loop (N+1); batch with `= ANY($1)` or `UNNEST` | review |
| D10 | MUST use keyset pagination with a hard maximum page size. MUST read the page in `platform::db::begin_list_read`, run the hybrid search for `q`, and index each sort key (ADR 0011) | review + plan-shape test |
| D11 | MUST choose delete strategy per table (hard / soft / never). Soft delete MUST use partial indexes on active rows, an archive table, and a retention job | review + test + `check-migrations` |
| D12 | MUST write a state transition as one conditional UPDATE (`... WHERE id = $1 AND tenant_id = $2 AND status = $expected`) and check `rows_affected`, or as a locked check-then-act in one transaction (D14); 0 rows or a wrong status → 409 `invalid_state`. Every edit of a stored record MUST send the `version` that it read (optimistic lock); a stale one → 409 `stale_version`. "Last save wins" is not an option | test (T07) + review |
| D13 | MUST back every business invariant with a database constraint as well as the service check: `CHECK` for ranges, `UNIQUE` for natural keys per Tenant (invoice number), partial `UNIQUE` for "one open X per Y". A service check alone loses a race | test (T07) + review + `check-migrations` |
| D14 | MUST do check-then-act in one transaction, with the checked row locked (`SELECT ... FOR UPDATE`) or replaced by one conditional statement. Never read in one transaction and write in another. Lock rows in a fixed order (by id) to avoid deadlocks. A row that other tables point to takes `FOR NO KEY UPDATE` (L015) | test (T07) + review |
| D15 | MUST write a migration that works with the running release and the next one: add, fill, switch, and remove in a later release. Never rename or drop a column that the running release reads | review |
| D16 | MUST protect each table with a `tenant_id` by row level security, enabled and forced, and reach it only in `platform::db::begin_tenant` (ADR 0019). An account reads its own rows across Tenants only in `begin_account`, on the tables that ADR 0022 names. The filter of S09 stays | test (`schema_security.rs`) + `check-migrations` |
| D17 | MUST set `SET LOCAL lock_timeout = '5s'` in a migration that changes an existing table: it then fails instead of blocking every request behind it | `check-migrations` |

## H — HTTP and API contract (detail: `rules/api.md`)

| ID | Rule | Enforced by |
|---|---|---|
| H01 | MUST annotate every handler with `#[utoipa::path]`, including every error response with `ErrorBody` | review (the openapi step shows the diff; it does not fail on a missing response) |
| H02 | MUST accept JSON bodies only through `ValidatedJson<T>`; request DTOs use `#[serde(deny_unknown_fields)]` | review |
| H03 | MUST take path and query input through `ValidatedPath<T>` and `ValidatedQuery<T>` (typed, `ErrorBody` on rejection); never axum's `Path`/`Query`, never parse strings by hand | clippy (`clippy.toml`) |
| H04 | MUST return DTOs, never `model.rs` structs | compiler (privacy) + review |
| H05 | MUST use status codes: 200 read/update, 201 create, 202 accepted job, 204 delete, 4xx from `AppError` | test |
| H06 | MUST NOT make a breaking contract change without telling the user and updating every web app | verify (`check --filter=...core-api`) |
| H07 | MUST commit the regenerated `openapi.json` with the change that caused it | CI (`Contract is current`) + review |
| H08 | MUST document the key of each protected operation as `x-permission`, equal to its `require` call. The frontend reads it from the contract (ADR 0017) | `check-backend-rules` |

## S — Security (detail: `rules/security.md`)

| ID | Rule | Enforced by |
|---|---|---|
| S01 | MUST call `actor.require(Permission::X)?` as the first statement of every protected handler. Exception "authenticated-only": a self-service handler skips `require`. It then reads or writes only rows of `actor.user_id()` (S05), and no permission key fits. Login is public | test (401/403; the exception: 401 and own-row scope) + review |
| S02 | MUST write an audit entry for every mutation, in the same transaction | test + review |
| S03 | MUST NOT log secrets, tokens, passwords, or full request bodies | review |
| S04 | MUST read secrets from config/env only; never commit them | review |
| S05 | MUST check row ownership/scope in the service when a permission alone is not enough (IDOR) | test + review |
| S06 | MUST keep the global body size limit; set per-route limits for uploads | review |
| S07 | MUST configure CORS with an explicit origin list; never `Any` with credentials | review |
| S08 | MUST pass `cargo deny check` (advisories, licenses, sources) | verify |
| S09 | MUST scope every Tenant-owned table and query to the actor's active Tenant: `tenant_id NOT NULL`, composite FK `(tenant_id, <ref>_id)` to Tenant-owned parents, `WHERE tenant_id = $actor_tenant` in every repository query. The Tenant comes from the token or session, never from the path, query, or body. Cross-Tenant access returns 404 | test (two-Tenant fixture) + review |
| S10 | MUST compute authority and money fields on the server: prices, totals, discounts, tax, balances, status, owner, `tenant_id`, `created_by`, and timestamps. Request DTOs carry ids, quantities, and user text only (`deny_unknown_fields` rejects the rest) | test + review |
| S11 | MUST require an `Idempotency-Key` header (UUID) on every POST that moves money or quota, creates a financial document, or triggers an external side effect (payment, refund, invoice, quota movement, message send). Store `(tenant_id, actor_id, key)` with a request hash and the response in the same transaction as the effect. Same key + same body → replay the stored response; same key + different body → 422 `idempotency_key_reused`; same key still running → 409 `idempotency_in_progress`. Keep keys 24 h Exception: a route in a user-approved S11 exception row of the module README SOP table (security.md → S11 exceptions) has no header; its replacement guard and tests are named there | test (T08) + review |
| S12 | MUST enforce money and quantity invariants: amounts and quantities > 0 unless the type allows 0, `CHECK` constraints in the table, `checked_*` arithmetic that returns an error on overflow (never wrap or saturate), refund ≤ paid, discount ≤ subtotal, one currency per Tenant | test + review |
| S13 | MUST NOT UPDATE or DELETE a posted financial or quota record (invoice, payment, refund, quota movement). Corrections are reversal entries that reference the original. A closed period accepts no new entries. The server sets `posted_at`; a client cannot backdate | test + review |
| S14 | MUST guard sensitive actions with separation of duties: discount above the Tenant limit, refund, void, quota adjustment, price change, and role or permission change each need a dedicated permission and a reason, and write an audit entry with before and after values. An actor cannot approve their own request and cannot grant a permission they do not hold, or act on an account that holds a permission they lack | test + review |
| S15 | MUST rate limit and lock out abuse-prone endpoints: login, OTP, password reset, invitation, export, and any endpoint that sends a message. Limit per account and per client IP (IPv6 by /64). Responses do not reveal whether an account exists | test + review |
| S16 | MUST verify every external callback (payment webhook): HMAC signature with a constant-time compare, timestamp tolerance (≤ 5 min), unique provider event id (replay → 200 no-op), idempotent processing, and the amount and status re-read from the provider API. Mark a payment paid only from a verified callback or a provider API read, never from a browser redirect | test + review |
| S17 | MUST keep the audit log append-only: the application DB role has INSERT and SELECT on `audit_logs`, no UPDATE, DELETE, or TRUNCATE. Redact sensitive fields in before and after values | test (`crates/platform/src/audit.rs` grant tests) + review (migration grants) |
| S18 | MUST protect exports: a dedicated permission, a row cap or a background job (J10), an audit entry, and CSV/XLSX formula-injection escaping (prefix `'` to text cells that start, after any `'`, with `=`, `+`, `-`, `@`, tab, or CR) | test + review |
| S19 | MUST validate uploads: size limit per route (S06), type allowlist by magic bytes (not the client `Content-Type`), random storage names, private storage, and short-lived signed URLs for download. Never serve user content inline with the user-supplied type | test + review |
| S20 | MUST keep each identity on its own route group and token audience: `/admin/*` accepts only an `Account` token, `/portal/*` only a `PortalAccount` token, `/v1/*` only an API client credential. A token of another audience is 401. Never decide the identity from a path, header, or body field (OWASP API5, ADR 0005) | test (cross-audience 401 per group) + review |
| S21 | MUST NOT fetch a URL that a user, a Tenant setting, or a job payload supplies unless it passes an allowlist of hosts and schemes. Block private, loopback, link-local, and metadata addresses after DNS resolution; follow no redirect to an unchecked host (SSRF, OWASP API7) | test + review |
| S22 | MUST bound the cost of every request: `statement_timeout` and `idle_in_transaction_session_timeout` on every API and worker connection (`platform::db::connect_runtime`), a pool `acquire_timeout` (`platform::db::pool_options`), the 30 s request timeout in `app.rs`, page size ≤ 100 (D10), no user-supplied regex or unbounded `LIKE '%…%'` on a large table without an index, and a size cap on arrays and strings in request DTOs (OWASP API4) | review + test (limits) |
| S23 | MUST treat third-party API responses as untrusted input: typed deserialization with validation, a timeout (C04), a size limit on the body, and no field that changes money, status, or permissions without a re-check against our own data (OWASP API10) | review |
| S24 | MUST keep the deployed surface known: no debug, test, or documentation route (Swagger UI, apalis board, `/openapi.json`) in production unless it sits behind authentication and a permission; every route is in `openapi.json` (OWASP API9) | review + test (route list) |
| S25 | MUST store credentials safely when this API owns them: passwords with `argon2id` in `spawn_blocking` (C01); tokens and API keys stored as a hash, compared in constant time; sessions revocable server-side; a password or key change revokes the old sessions (OWASP API2) | test + review |
| S26 | MUST NOT write user input into a log line, a header, or a redirect target unescaped: `tracing` Debug fields (`?value`, escapes CR/LF) for user values, no CR or LF in header values, and redirects only to a fixed or allowlisted target | review |
| S27 | MUST let one key finish one task. A choice from another module comes from an options endpoint that a key opens through `references()`; it answers `id`, `label`, and `hint` only. Never ask for the read key of another module to fill a form. The save checks the id again (ADR 0017) | test (task with only its key; 403 on the other page) + review |
| S28 | MUST NOT store the value of personal data of a participant in an audit row: only ids, names of fields, and the outcome of the action (`done`, `refused`), never a score or an answer. Audit rows live 2 years, the data of an event 1 year | test + review |

OWASP Top 10:2025 and API Top 10:2023 map to these rules in `rules/owasp.md`; every security review reports each item.

## J — Background jobs (detail: `rules/jobs.md`)

| ID | Rule | Enforced by |
|---|---|---|
| J01 | MUST run job handlers in the worker process (`bin/worker.rs`), never inside the API process | review |
| J02 | MUST enqueue jobs caused by a DB change through the outbox in the same transaction; direct enqueue only when no DB change is involved | review |
| J03 | MUST make every job handler idempotent (delivery is at-least-once) | test + review |
| J04 | MUST put only ids and small parameters in a payload; the handler reloads data from the database | review |
| J05 | MUST let apalis-redis own the retry (no `.retry(..)` layer), capped by `give_up_after`; permanent failures return `AbortError` | review |
| J06 | MUST keep handlers thin: decode, call one service method, map the error | review |
| J07 | MUST name queues `<module>.<job>` and keep one payload type per queue | review |
| J08 | MUST run the queue Redis with `maxmemory-policy noeviction` and AOF persistence; never share it with a cache | review (ops) |
| J09 | MUST run each cron schedule on exactly one scheduler instance | review |
| J10 | MUST store progress and results that users see in Postgres, not only in Redis | review |
| J11 | MUST end a stored run (`imports`, `exports`) that shows no progress for its limit, through a schedule. Each chunk writes only while the status is `running`, so an ended run cannot continue | test |
| J12 | MUST give each queue worker `.timeout(..)` and `.catch_panic()`: a hung job holds a slot for ever, and a panic must count as a failed try | review |

## T — Tests (detail: `rules/testing.md`)

| ID | Rule | Enforced by |
|---|---|---|
| T01 | MUST test every service method: success plus every error variant it can return | review |
| T02 | MUST have at least one HTTP test per endpoint; protected endpoints also test 401 and, when they check a permission, 403. An authenticated-only endpoint (S01 exception) tests 401 and own-row scope, and has no 403 test | review |
| T03 | MUST start a bug fix with a test that fails for the bug | review |
| T04 | MUST use real Postgres via `#[sqlx::test]`; MUST NOT mock the database | review |
| T05 | MUST NOT use `#[ignore]`, delete assertions, or loosen lints to make the gate pass | review |
| T06 | MUST name tests as behavior sentences and keep them independent of order and shared data | review |
| T07 | MUST test concurrency for every endpoint or service method that moves money or quota or changes a status: run N ≥ 10 parallel calls on `#[sqlx::test]` (`futures::future::join_all` on a cloned pool) and assert the invariant (exactly one success, no oversell, final balance) | review |
| T08 | MUST test idempotency for every S11 endpoint: same key twice → identical response and one side effect; same key with a different body → 422; parallel calls with one key → one effect; for an S11 exception route: a replay and parallel calls give one state change and one mail (AB tests named in the README) | review |
| T09 | MUST assert the statement count of every list and detail endpoint or service method: the count is the same for 1 row and for 20 rows (N+1 guard, D09). Use the `count_queries` test helper | test |
| T10 | MUST test Tenant isolation for every Tenant-owned endpoint: an actor of Tenant B gets 404 on Tenant A's record and never sees it in a list (S09) | review |
| T11 | MUST turn each row of the module's abuse-case table (`docs/modules/<module>/README.md` → Abuse cases) into a test: tampered field, negative or overflowing amount, forbidden discount, edit of a posted record, replayed webhook | review |
| T12 | MUST keep k6 in two tiers: dev correctness scenarios (`tests/k6/correctness/`) assert status codes and invariants with no latency thresholds; performance scenarios (`tests/k6/perf/`) run only on the VPS or staging with a release build. Never run k6 against production without the user's written approval | review |
| T13 | MUST test a cursor, a CSV parser, and a score rule with random input (`proptest`), next to the fixed examples: a round trip keeps the value, and no input panics | review |
