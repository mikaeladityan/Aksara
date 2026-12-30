---
name: backend-database
description: 'Backend database work: sqlx migrations, tables, indexes, constraints, delete strategy and soft delete, query!/QueryBuilder, transactions and locks, .sqlx offline errors, slow queries. Use for any change to schema, migrations/, repository.rs, or SQL — "bikin tabel", "add a column", "query lambat".'
---

# Database — Migrations, Queries, Transactions

Stack: PostgreSQL + `sqlx` 0.9. Migrations live in `apps/core-api/migrations/`; offline query
metadata lives in `.sqlx/` at the workspace root. Both are committed.

Rules: D01–D17 (`../backend-dev-flow/references/rules/data.md`). Read only the reference you need:

| Reference | Read when |
|---|---|
| `references/queries.md` | Writing `query!`/`query_as!`, type overrides, enums, dynamic filters, bulk insert |
| `references/soft-delete.md` | A table uses soft delete, or you add/change the retention job |
| `references/offline-troubleshooting.md` | `.sqlx` errors, compile-time query errors, CI failures |
| `references/performance.md` | Slow query, index design, `EXPLAIN` |
| `references/schema-design.md` | A new table or a big schema change: normalization check, column rules, hot path, privileges, a reference schema |

## Local setup

```bash
cargo install sqlx-cli --no-default-features --features rustls,postgres
pg_isready                      # host Postgres (Homebrew); no Docker — AGENTS.md → Local setup
# .env → DATABASE_URL=postgres://<user>@localhost:5432/aksara_dev
```

Run `sqlx` commands from `apps/core-api` (where `migrations/` and `.env` are).

`cargo sqlx prepare` runs from the repo root. sqlx-cli loads `.env` from the current directory
and its parents only (`dotenvy::dotenv()`), so from the root it never sees `.env`.
Run it through `bun .agents/skills/backend-verify/scripts/backend-verify.ts --only sqlx`,
which loads `DATABASE_URL` itself (an exported value wins) and then runs `--check`. Shell
state does not persist between tool calls, so an `export` in one call is gone in the next.

The `query!` macros search from `apps/core-api` upward, so they do read `.env` at build time.
Put `SQLX_OFFLINE=true` in `.env` and `.env.example`: otherwise every build and every
rust-analyzer run connects to the database. `cargo sqlx prepare` sets `SQLX_OFFLINE=false` for
its own check, so it still works.

## Migration workflow (D01)

```bash
cd apps/core-api
sqlx migrate add -r create_customers   # -r: reversible (.up.sql + .down.sql)
sqlx migrate run
sqlx migrate info                       # the top installed migration must be yours
sqlx migrate revert                     # prove the down script works
sqlx migrate run
```

A new migration file needs `build.rs` (`backend-dev-flow` → bootstrap) so the next build
re-embeds `migrations/`. Deploys apply migrations with the `migrate` binary, not `sqlx-cli`.

```bash
bun .agents/skills/backend-verify/scripts/backend-verify.ts --only sqlx   # from the repo root; loads DATABASE_URL itself
```

Every new table:

1. Header comment with the **delete strategy** (never / hard / soft) and, for soft delete,
   the retention days (D11).
2. `id UUID PRIMARY KEY` (filled with `Uuid::now_v7()` in Rust).
3. `created_at` and `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`.
4. Money `BIGINT`, status as a Postgres `ENUM`, text with `CHECK (char_length(..) BETWEEN ..)` (D07, G12).
5. FK columns `<entity>_id UUID NOT NULL` with a named constraint, an `ON DELETE`, and **an index** (D02, D13).
6. Indexes for the list query and every filter column (D02). Soft delete → partial indexes.
7. Normalization check done and written in the module `data.md` (`references/schema-design.md` §1).
8. Tenant-owned table: `tenant_id UUID NOT NULL` with a named foreign key, every unique index starts with
   `tenant_id` (S09, D13), and the row level security block of D16. Global tables (no Tenant) say so in the header comment.

Never edit a merged migration. Add a new one.

### Changing a table that already has data

- First statement: `SET LOCAL lock_timeout = '5s';` (D17).
- A `NOT NULL` column: with a constant default in one step; without one, add as nullable → fill in the worker →
  `NOT NULL … NOT VALID` → `VALIDATE` (D17).
- A `-- D15: <reason>` line in each file that drops, renames, or tightens something.
- Rename: add new column → write both → switch reads → drop old column, across releases.
- Index on a large table: `CREATE INDEX CONCURRENTLY` in its own migration with
  `-- no-transaction` as the first line.
- Soft-delete table: change its `_deleted` archive table in the same migration (D11).

## Executors and transactions (A05, D03)

| Repository signature | When |
|---|---|
| `db: impl PgExecutor<'_>` | One query. Call with `&self.db` or `&mut *tx`. |
| `conn: &mut PgConnection` | Several queries in sequence. Call with `&mut tx`. |

```rust
let mut tx = self.db.begin().await?;
let invoice = repository::insert_invoice(&mut *tx, &data).await?;
repository::insert_lines(&mut tx, invoice.id, &lines).await?;
audit::record(&mut *tx, AuditEntry::new(actor, "invoices.create", invoice.id)).await?;
tx.commit().await?; // dropping tx without commit rolls back, including on `?`
```

- Lock rows you will decide on: `SELECT ... FOR UPDATE` inside the transaction.
- Take each advisory lock that a commit trigger takes before any row lock, in the documented order.
- Write `clock_timestamp()`, not `now()`, for a time set after a lock wait and compared with newer rows.
- Scope a cleanup `DELETE` by every column of the read that decided it, never by the key alone.
- Counters and quota: atomic `UPDATE ... SET x = x - $n WHERE x >= $n`; check `rows_affected()` (D08).
- No HTTP or email calls while a transaction is open.
- Cross-module transactions: `../backend-dev-flow/references/cross-module.md`.

## Done checklist

- [ ] `bun scripts/check-migrations.ts` has no problem.
- [ ] Migration reversible and tested with revert + run (D01).
- [ ] Delete strategy in the header comment; soft delete has partial indexes, archive table, retention entry (D11).
- [ ] Every FK and filter/sort column indexed (D02).
- [ ] Normalization check done: BCNF or 3NF, each denormalization has a reason (`references/schema-design.md`).
- [ ] No string-built SQL; sort columns from an enum (D04, D05).
- [ ] No query inside a loop (D09).
- [ ] `backend-verify.ts --only sqlx` green (prepare and `--check`) and `.sqlx/` committed (D06).
- [ ] Before a revert, run `sqlx migrate info`. Revert only when the top installed migration is the one you mean.
- [ ] `sqlx migrate revert` round-trip done; the command asks for permission in Claude Code.
