# Rules A and E — Architecture and Errors

## A01 — Module layout

Modules are grouped by identity (ADR 0006). A module of one identity lives in
`src/modules/admin/<feature>/` (`/admin/*`) or `src/modules/portal/<feature>/` (`/portal/*`). A
domain module that both identities use lives in `src/modules/<feature>/`, never in `crates/platform/`. It has no
route: each identity folder exposes it with thin handlers. An identity folder may call a domain service; a domain module never imports an identity folder,
and `admin/` and `portal/` never import each other (A03).

In every rule, skill, and template, `modules/<feature>/`, `modules/<module>/`, and
`modules/<m>/` mean the module folder relative to `modules/`: `admin/auth`, `portal/auth`, or a
domain module such as `tenants` (N11).

```
src/modules/<feature>/
├─ mod.rs          # //! doc + private `mod` declarations + `pub(crate) use` of the public API
├─ routes.rs       # pub(crate) fn router() -> OpenApiRouter<AppState>
├─ handlers.rs     # #[utoipa::path] + thin handlers
├─ service.rs      # #[derive(Clone)] pub struct XxxService — business rules
├─ repository.rs   # pub(super) free functions with SQL
├─ model.rs        # pub(super) row structs, never serialized
├─ dto.rs          # request/response types (serde + utoipa + validator)
├─ error.rs        # enum XxxError + From<XxxError> for AppError
└─ tests.rs        # #[cfg(test)] service + repository tests
```

Re-export from `mod.rs` only what other code uses today. An unused `pub(crate) use` triggers
`unused_imports`, and `-D warnings` fails the build. That is intended: it keeps the public
surface honest.

A module may add files when one grows too large (`service/transitions.rs`, `dto/report.rs`).
It must not add a new layer kind (no `utils.rs`, `helpers.rs`, `common.rs` inside a module).
Shared code goes to `crates/platform/src/` only when two or more modules use it.

## A02 — Talk to other modules through their service

```rust
// ❌ orders reads the event_packages table directly
sqlx::query!("SELECT quota FROM event_packages WHERE id = $1", id)

// ✅ orders asks the owner
self.event_packages.reserve_quota(&mut tx, item.package_id, item.qty).await?;
```

The compiler blocks access to private items. It does not block raw SQL against another
module's table, so review must catch that. Foreign keys to another module's table are allowed;
they protect integrity without coupling code.

## A03 — Acyclic dependencies

Inside one crate, Rust allows modules to reference each other in a cycle. A cycle means
neither module can move to its own crate. If A needs B and B needs A:
- move the shared part into a third module both depend on, or
- make one direction an event (`../cross-module.md` §Events).

Write each module's dependencies in its `mod.rs` `//!` doc. `AppState::new` constructs
services in dependency order, so a cycle also shows up there.

## A04 — Layer responsibilities

| Layer | Does | Does not |
|---|---|---|
| handler | Extract input, `actor.require(..)`, call one service method, wrap the response | Business `if`s, SQL, loops over data, transactions |
| service | Business rules, transactions, cross-module calls, audit | Import `axum`, know status codes, build SQL strings |
| repository | One SQL operation per function, map rows to `model` structs | Business decisions, call other repositories' modules |

## A05 — Repository functions

```rust
// One query → impl PgExecutor (works with &PgPool and &mut *tx)
pub(super) async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<EventPackage>>

// Several queries in sequence → &mut PgConnection (an `impl PgExecutor` is consumed by one use)
pub(super) async fn replace_lines(conn: &mut PgConnection, order_id: Uuid, lines: &[NewLine]) -> sqlx::Result<()>
```

Repositories return `sqlx::Result`. The service converts to `XxxError`.

## A06 — Wiring

`AppState::new` is the only place that constructs services. Construction order follows the
dependency DAG. Handlers get services with `State<XxxService>` through `#[derive(FromRef)]`.
Two fields of the same type in `AppState` break `FromRef`; wrap one in a newtype if needed.

## A07 — No single-implementation traits

`trait EventPackageRepository` + `struct PgEventPackageRepository` adds generics or `dyn` to every
caller and buys nothing: there is one database and tests use the real one (T04). Create a
trait only for external IO that has a real and a fake variant (email, payment, file storage),
and prefer an enum over `dyn` (see `../../../backend-testing/references/external-io.md`).

## E01 — Error per module, rendered once

Each module has its own `XxxError` enum and one `From<XxxError> for AppError` mapping.
Full example (`EventPackageError`): `../../../backend-module/templates/02-error-dto.md`.

Variant names describe the business situation (`InsufficientQuota`, `InvalidTransition`),
not the technical cause. Error messages are safe to show to the user.

## E02 — No blanket `From<sqlx::Error>` for `AppError`

With it, a handler can skip the module error. Every DB error then becomes a 500, and a
duplicate code looks like a server crash instead of a 409.

## E03 — Constraint violations become business errors

```rust
fn map_write_error(err: sqlx::Error, code: &str) -> EventPackageError {
    if is_unique_violation(&err) {
        EventPackageError::DuplicateCode(code.to_owned())
    } else {
        EventPackageError::Db(err)
    }
}
```

Do not pre-check with `SELECT` and then `INSERT`. Another request can insert between the
two statements (TOCTOU). Let the constraint decide and map the error.

## E04 — Do not leak internals

`AppError::Internal` logs the full error once and returns a generic message. Never put
`sqlx::Error` text, file paths, or stack traces in a response. Do not log the same error at
every layer; the boundary logs it.

## E05 — `anyhow` stays at the edges

`anyhow::Error` erases the error type, so callers cannot match on it. Use it in `main.rs`,
`bin/`, config loading, and as the payload of `AppError::Internal`. Module APIs return their
own `XxxError`.
