---
name: backend-dev-flow
description: 'Entry point for ALL Rust backend work in apps/core-api or crates/ (Axum, sqlx, utoipa). Picks the path, runs the preflight, routes each layer to its backend skill, and holds the backend rule catalog. Use first for any backend feature, endpoint, query, permission, test, refactor, or bug.'
---

# Rust Backend — Entry Point

**Team mode position:** `BE`. The contract files belong to `ARC` (`docs/team.md` → Position boundary).

`apps/core-api` is a **modular monolith organized by feature**. Each business feature lives in
`src/modules/<feature>/` with its own HTTP layer, logic, and SQL. This mirrors the TS
"modules architecture": a change to one feature stays inside one folder, and a module can
later move into its own crate without a large refactor.

## 1. Choose the path

**Fast path** — a small, reversible change inside one module, for example a message fix or a
query filter. It has none of these triggers:
- migration, new endpoint, new permission, or auth change;
- contract change: any `openapi.json` diff, also an added response field;
- transaction/data-integrity change, cross-module call, or destructive operation;
- unclear business rule, or a bug with an unknown root cause.

→ Read only the affected files, make the change, add or adjust its test, run `backend-verify`.

**Standard/Full path** — any tier above Fast (`docs/ai-development-flow.md` §2). Continue with steps 2–4.

## 2. Preflight (Standard/Full path)

Load context before you write code, so the change matches what already exists:

1. Read `src/modules/<feature>/mod.rs` and `service.rs` of the module you change (or of the
   closest existing module, for a new one). Copy its patterns, not patterns from memory.
2. Read the migrations that created or changed the tables involved (`apps/core-api/migrations/`).
3. Read `references/rules.md` once per session. Other skills cite its rule IDs. Run
   `bun docs/lessons/lessons.mjs find backend <words>` and read each hit.
4. Run `feature-context-load`, or read `docs/modules/<feature>/` and the plan in `docs/plans/`.
5. State the plan in a few lines, each with a verify step:
   `1. Add migration → verify: sqlx migrate run + revert`.

## 3. Layer → skill map

Work in this order. The compiler checks each layer against the one before it.

| Step | Layer | Skill |
|---|---|---|
| A | Migration, query, transaction | `backend-database` |
| B | New module scaffold (model, error, dto, repository, service, handlers, routes) | `backend-module` |
| B' | New or changed endpoint in an existing module | `backend-endpoint` |
| C | Permission key, choice from another module | `rbac` |
| C | Token, session, actor and Tenant scope in the service | `backend-auth` |
| C' | Work outside the request: email, import/export, sync, cron, retention | `backend-jobs` |
| C'' | A screen must follow a job or a change of another user | `live-updates` |
| D | Tests (written with or before each layer) | `backend-testing` |
| gate | Security review — record and fix the findings before the code review | `backend-security-review` |
| gate | Code review against `references/rules.md` | `backend-code-review` |
| done | Quality gate — required before you say "done" | `backend-verify` |

Run `cargo clippy` after each layer, not only in `backend-verify`. Split a function over 60
lines or 5 arguments before you commit.

Typical sequences:
- New feature: A → B → C → D → security gate → review gate → verify.
- New endpoint: (A) → B' → C → D → security gate → review gate → verify.
- Bug fix: run `bug-fix` (root cause, failing test first, smallest fix, review, verify). Job type comes first: `start-feature` step 0.

## Execution mode and gates

On the Standard/Full path, the start bundle asks the mode once: `Execution mode? 1 = Full execution, 2 = Step-by-step.`
Before each task, write `Invoking <skill> for <layer>.` Mode 2 then stops before each task; one task is one layer.
Both gates (`backend-security-review`, `backend-code-review`) close without a user stop; they stop only for a `docs/ai-development-flow.md` §5 blocker. The Fast path runs its plan mini in mode 1.
Details: `docs/ai-development-flow.md` §5.

## 4. Core rules (summary)

Integrity rules that the summary below does not repeat but every money, quota, status, or
Tenant-owned path must meet: S09–S14 (Tenant scope, server-computed fields, idempotency, own
permission for sensitive actions), D12–D14 (conditional UPDATE, invariant constraints, row
locks), T07–T11 (race, idempotency, statement count, Tenant isolation, abuse-case tests).

The full catalog with IDs and reasons is `references/rules.md`. The short form:

- **Module layout.** `mod.rs` re-exports only what other code uses: `router`, `XxxService`, and
  types that another module needs. Everything else stays private (`pub(super)`). [A01]
- **Boundaries.** Other modules call only `XxxService`. They never use another module's
  repository, model, or tables. [A02] Module dependencies form a DAG. [A03]
- **Layering.** handler → service → repository. Handlers are thin. Business rules live in the
  service. SQL lives in the repository. Services never import `axum`. [A04]
- **Repositories** are free functions that take `impl PgExecutor<'_>` (one query) or
  `&mut PgConnection` (several queries), so the service picks pool or transaction. [A05]
- **Errors.** Each module has `enum XxxError` plus `From<XxxError> for AppError`. Only `AppError`
  renders HTTP. [E01]
- **State.** `AppState` + `#[derive(FromRef)]`. No DI container, no globals, no `Arc<Mutex<PgPool>>`. [A06]
- **No panics, no `unsafe`, no lossy casts, no `println!`.** Clippy enforces these. [G01–G04]
- **SQL** is parameterized, batched (no N+1), and transactional for multi-write changes. [D03, D04, D09]
- **Delete strategy** is chosen per table; soft delete needs partial indexes, an archive table, and a retention job. [D11]
- **Authorization** is explicit in every protected handler: `actor.require(Permission::X)?`. [S01]
- **Audit.** Every mutation writes an audit entry in the same transaction. [S02]
- **Jobs** run in the worker; jobs caused by a DB change go through the outbox; handlers are idempotent. [J01–J03]
- **Tests** run against real Postgres with `#[sqlx::test]`. No database mocks. [T04]

## References

Read a reference only when the task needs it:

| File | Read when |
|---|---|
| `references/rules.md` | Once per session; before a review. Index of all MUST / MUST NOT rules |
| `references/rules/rust-code.md` | Details and examples for G (Rust code) and C (async) rules |
| `references/rules/architecture.md` | Details for A (architecture) and E (errors) rules |
| `references/rules/data.md` | Details for D (data, SQL, soft delete) rules |
| `references/rules/api.md` | Details for H (HTTP contract, status codes, URLs) rules |
| `references/rules/security.md` | Details for S (authorization, audit, secrets) rules |
| `references/rules/testing.md` | Details for T (tests) rules |
| `references/rules/jobs.md` | Details for J (background jobs, outbox, Redis) rules |
| `references/bootstrap.md` | Touching `lib.rs`, `main.rs`, `bin/`, `config.rs` |
| `references/app-and-state.md` | Touching `app.rs` (routes, middleware, OpenAPI security) or `state.rs` (wiring services) |
| `references/errors.md` | Touching `error.rs`, a module `error.rs`, `Validated*` extractors, DB error helpers |
| `references/cross-module.md` | One module calls another, shares a transaction, or emits an event |
| `references/audit-log.md` | Writing a mutating service method |
| `references/anti-patterns.md` | Tempted to add an abstraction; reviewing code |
| `references/dependencies.md` | Adding a crate; editing `Cargo.toml`, `turbo.json`, `package.json` |
| `references/crate-split.md` | Build is slow or a module must become its own crate |
