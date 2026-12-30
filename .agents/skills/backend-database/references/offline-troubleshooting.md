# Offline Mode (`.sqlx/`) and Troubleshooting

`query!` macros connect to the database at compile time. Without a database (CI, a fresh
clone), sqlx reads the cached metadata in `.sqlx/` instead.

```bash
# From the repo root. The local DB must run and have all migrations applied.
# From the repo root, through the verify script (it loads DATABASE_URL; sqlx-cli alone does not
# see .env from the root). Runs prepare, then --check.
bun .agents/skills/backend-verify/scripts/backend-verify.ts --only sqlx   # after any query! change
# CI runs the bare form with DATABASE_URL exported:
#   cargo sqlx prepare --workspace --check -- --all-targets --all-features
```

CI sets `SQLX_OFFLINE=true`.

Keep `-- --all-targets --all-features`. sqlx-cli runs `cargo check` with these trailing args
(`sqlx-cli` `prepare.rs`). Without them it compiles only the library and the binaries, so a
`query!` in a `#[cfg(test)]` module or in `tests/` gets no cache file. CI then fails with
"no cached data for this query".

| Error | Cause | Fix |
|---|---|---|
| `no cached data for this query` / `.sqlx` out of date | Query added or changed without `prepare` | `cargo sqlx prepare --workspace -- --all-targets --all-features`, commit `.sqlx/` |
| `relation "xxx" does not exist` (compile time) | Local DB not migrated | `cd apps/core-api && sqlx migrate run` |
| `DATABASE_URL must be set` (CI) | Offline mode not enabled | `SQLX_OFFLINE=true` |
| `expected i32, found i64` | Rust type does not match the column | `INT4`→`i32`, `INT8`/`BIGINT`→`i64`, `NUMERIC`→`Decimal`, `TIMESTAMPTZ`→`OffsetDateTime`, `DATE`→`Date` |
| `expected Option<T>, found T` (or reverse) | Nullability inferred differently | Fix the schema, or use `"col!"` / `"col?"` overrides |
| `migration N was previously applied but has been modified` | A merged migration was edited | Restore the original file; write a new migration |
| `migration N was previously applied but is missing` | Branch switch with different migrations | `sqlx migrate info`, then `sqlx migrate revert` on the old branch when its migration is on top, or recreate the local DB |
| `#[sqlx::test]` fails to connect | Postgres down or `DATABASE_URL` wrong | Start Postgres; do not skip tests (T05) |
| `too many connections` during tests | Many parallel test DBs | Raise local `max_connections`, or `cargo test -- --test-threads=4` |

Reset the local database:

```bash
cd apps/core-api && sqlx database drop -y && sqlx database create && sqlx migrate run
```
