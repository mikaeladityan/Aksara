# Rules G and C — Rust Code, Async, Dependencies

Most G rules are enforced by the lint set in the root `Cargo.toml` (see `../dependencies.md`).
When clippy rejects code, fix the code. Do not weaken the lint.

## G01 — No panics outside tests

A panic in a request path aborts that request without a proper response and hides the cause.
Return an error instead.

```rust
// ❌
let id = params.get("id").unwrap();
let price: i64 = input.price.parse().expect("price");

// ✅
let package = repository::find_by_id(&self.db, id).await?.ok_or(EventPackageError::NotFound(id))?;
let price = i64::try_from(raw).map_err(|_| EventPackageError::InvalidPrice)?;
```

Bootstrap code returns `anyhow::Result` from `main` and uses `?` with `.context(...)`.
`clippy.toml` allows `unwrap`/`expect`/`panic` in tests only.

## G02 — No `unsafe`

`unsafe_code = "forbid"` in workspace lints. Nothing in a web backend needs it.

## G03 — Log with `tracing`

`println!` output has no level, no fields, and no request context. Use structured fields:

```rust
tracing::info!(package_id = %id, "package created");
tracing::warn!(error = ?err, "sheet sync failed, will retry");
```

## G04 — No lossy numeric casts

`as` silently truncates, wraps, or loses sign. Choose a type that converts losslessly with
`From`, or use `TryFrom` and handle the error.

```rust
// ❌
let limit = query.limit as usize;

// ✅ u16 → i64 and u16 → usize are both lossless `From` conversions
let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT); // u16
let rows = repository::list(&self.db, i64::from(limit) + 1, cursor).await?;
let has_more = rows.len() > usize::from(limit);
```

## G05 — `#[expect]` with a reason, never bare `#[allow]`

`#[expect]` fails when the lint stops firing, so stale suppressions disappear. The `reason`
documents the decision. `allow_attributes_without_reason` enforces the reason part.

```rust
#[expect(clippy::too_many_lines, reason = "single SQL statement; splitting hurts readability")]
```

The one exception is a lint that fires in some build targets but not others. Example:
`tests/it/common/integrity.rs` builds in the library tests (`crate::test_support`) and in the
`it` binary, and each uses a different subset. `#[expect]` would fail in the target where the lint
does not fire, so use `#[allow(lint, reason = "...")]` there. A file that only `tests/it`
builds uses `#[expect]`.

## G06 — Do not discard a `Result`

`let _ = tx.rollback().await;` hides failures. Propagate with `?`. If ignoring is correct,
write why on the same line:

```rust
// Best effort: the job is retried by the scheduler if this notification fails.
if let Err(err) = notifier.send(&msg).await {
    tracing::warn!(error = ?err, "notification failed");
}
```

## G07 — No clone to silence the borrow checker

`.clone()` on a `String`/`Vec`/struct to escape a borrow error usually hides a design problem
(wrong ownership or wrong scope). Borrow (`&x`), move the value, or restructure. Cloning
`PgPool`, a service, or an `Arc` is fine; those are reference-counted handles.

## G08 — Borrow what you only read

```rust
// ❌ forces callers to allocate
fn normalize_code(code: String) -> String
// ✅
fn normalize_code(code: &str) -> String
```

Take ownership only when the function stores or consumes the value.

## G09 — Enums, not boolean flags

```rust
// ❌ what does `true` mean at the call site?
svc.list(query, true).await
// ✅
svc.list(query, Include::Archived).await
```

## G10 — No wildcard imports

Wildcards hide where names come from and break when the source adds a name. There is no
exception: `warn-on-all-wildcard-imports = true` (`clippy.toml`) also rejects `use super::*;`
in `#[cfg(test)] mod tests` and prelude globs. Import each name.

## G11 — Small functions

A long service method usually mixes validation, persistence, and side effects. Extract
private helpers (`fn validate_transition`, `fn map_write_error`). More than five parameters →
pass a struct (`NewInvoice { .. }`).

## G12 — Make illegal states unrepresentable

```rust
// ❌ status as text; any typo compiles
pub status: String,
// ✅ Postgres enum + Rust enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type, Serialize, Deserialize, ToSchema)]
#[sqlx(type_name = "order_status", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus { Draft, Confirmed, Paid, Cancelled }
```

Put state transitions on the enum (`fn can_transition_to(self, next: Self) -> bool`) and unit-test them.
Use `Option<T>` only when "absent" is a real business state, not as a placeholder for "not loaded yet".

## G13 — rustfmt

Run `cargo fmt --all`. The repo `rustfmt.toml` holds the settings. Never hand-format.

## G14 — Comments and docs

- English. Explain **why** (constraint, business rule, trade-off). Do not narrate the code.
- `///` on every `pub` method of a service: what it does, which errors it returns and when.
- `//!` at the top of each module `mod.rs`: what the module owns and which modules it depends on.

## G15 — Dependencies

- Add the crate to `[workspace.dependencies]` first, then `xxx.workspace = true` in the crate.
- Say in the PR why the standard library or an existing dependency is not enough.
- No git or path dependencies outside the workspace. `cargo deny check` enforces sources,
  licenses, and security advisories.

## C01 — Do not block the async runtime

A blocking call stalls every request on that worker thread.

| Blocking | Use instead |
|---|---|
| `std::fs::read` | `tokio::fs::read` |
| `std::thread::sleep` | `tokio::time::sleep` |
| CPU-heavy work (hashing passwords, parsing a large XLSX, image resize) | `tokio::task::spawn_blocking(move \|\| ...)` |

## C02 — No `std::sync::Mutex` guard across `.await`

The guard is not `Send` across the suspension point and can deadlock. Copy the data out and
drop the guard before awaiting, or use `tokio::sync::Mutex` when the lock must span an await.
Shared mutable state in a web backend is rare; prefer the database.

## C03 — No fire-and-forget for required work

A spawned task dies with the process and its error is invisible. Use the outbox and a
background job (J02, `backend-jobs` skill) for work that must complete.

## C04 — Timeouts on outbound calls

Every HTTP client call, SMTP send, or external API call has an explicit timeout
(`reqwest::Client::builder().timeout(..)` or `tokio::time::timeout`). A hung dependency must
not hold a request or a DB transaction open.

## C05 — Bounded channels

`mpsc::channel(capacity)` gives back-pressure. An unbounded channel turns a slow consumer
into a memory leak.

## C06 — Long streams end

**Why.** axum waits for every open response at shutdown, so one open SSE stream blocks a deploy. A stream
that never checks its session keeps sending after a sign-out. Pattern: `live-updates` →
`references/sse-backend.md`.

## G16 — File size

A file above 500 lines, without its tests, holds more than one responsibility. Split it inside the module folder:
`service/org.rs` becomes `service/divisions.rs` and `service/positions.rs`. Large tests move to a child file
`tests.rs`. Never create `utils.rs` for the rest (A01). The check holds a list of older files with their size.
Lower a number when you split a file. Never raise one.

## C07 — Cancellation

**Why.** A user closes the tab, or the 30-second timeout fires. axum drops the future of the handler at its current
`.await`. Everything after that line never runs, and nothing reports it.

```rust
// ❌ the client leaves after the commit: the Account changed, the mail never goes out
tx.commit().await?;
self.mailer.send(welcome).await?;

// ✅ the effect is a row of the same transaction (J02)
outbox::enqueue(&mut *tx, WELCOME_MAIL, &payload).await?;
tx.commit().await?;
```

- The `commit()` itself can be the dropped line. The change may be stored while the client reads a 504. The screen
  shows an uncertain result (DS-M07), and a repeat uses the same `Idempotency-Key` or `version`.
- A permit or a counter is released by a guard with `Drop`, never by a line after the `.await`.
- The request log writes status 499 for a request that the client gave up.

## G17 — Id types

`fn grade(event: Uuid, participant: Uuid)` accepts both arguments in the wrong order. Use one type per id:
`#[derive(sqlx::Type, Serialize, Deserialize, ToSchema)] #[sqlx(transparent)] struct EventId(Uuid);`. Only ids that appear together
in one signature need this.
