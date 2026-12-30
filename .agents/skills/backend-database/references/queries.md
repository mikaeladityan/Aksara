# Query Patterns

## Default: compile-time checked macros

```rust
sqlx::query_as!(
    Customer,
    r#"SELECT id, name, email, tier AS "tier: CustomerTier", created_at, updated_at
       FROM customers
       WHERE id = $1 AND deleted_at IS NULL"#,
    id,
)
.fetch_optional(db)
.await
```

| Fetch | Use |
|---|---|
| `fetch_one` | Exactly one row must exist (`INSERT ... RETURNING`) |
| `fetch_optional` | Zero or one row (lookup by id) |
| `fetch_all` | List (always with `LIMIT`) |
| `execute` | No rows returned; check `rows_affected()` |
| `query_scalar!` | One column (`SELECT count(*)`, `SELECT EXISTS(...)`) |

## Column overrides

Write them in the column alias:

| Alias | Meaning | Typical use |
|---|---|---|
| `"tier: CustomerTier"` | Decode as this Rust type | Postgres enum, newtype |
| `"total!"` | Force NOT NULL | `COUNT`, `SUM` with `COALESCE`, columns Postgres cannot infer |
| `"note?"` | Force nullable | Columns from the right side of a `LEFT JOIN` |
| `"total!: i64"` | Both | `SUM(price)::bigint AS "total!: i64"` |

## Postgres enums

```sql
CREATE TYPE customer_tier AS ENUM ('regular', 'silver', 'gold');
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type, Serialize, Deserialize, ToSchema)]
#[sqlx(type_name = "customer_tier", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum CustomerTier { Regular, Silver, Gold }
```

Adding a value: `ALTER TYPE customer_tier ADD VALUE 'platinum';` in its own migration.
Removing a value requires a new type; plan it as a multi-step migration.

## Optional filters with a fixed shape

The explicit cast tells Postgres the parameter type when the value is `NULL`:

```sql
WHERE deleted_at IS NULL
  AND ($1::text IS NULL OR name ILIKE '%' || $1 || '%')
  AND ($2::customer_tier IS NULL OR tier = $2)
ORDER BY created_at DESC, id DESC
LIMIT $3   -- bind limit + 1: CursorPage::from_rows needs the extra row (D10)
```

A fixed-shape query still pages through `platform::pagination` (D10): add the keyset condition
with `QueryBuilder`, or keep a fixed sort and bind the cursor values yourself.

Sort a key list that code compares with `ORDER BY key COLLATE "C"`. The database collation can
change the order.

## Dynamic filters and sort: `QueryBuilder`

Use when filters or sort columns vary too much for one static query. `QueryBuilder` is not
checked at compile time, so every branch needs a test.

```rust
let mut qb = sqlx::QueryBuilder::<sqlx::Postgres>::new(
    "SELECT id, name, email, tier, created_at, updated_at FROM customers WHERE deleted_at IS NULL",
);
if let Some(name) = &filter.name {
    qb.push(" AND name ILIKE ").push_bind(format!("%{name}%")); // value bound, not concatenated
}
if let Some(tier) = filter.tier {
    qb.push(" AND tier = ").push_bind(tier);
}
if let Some(cursor) = &cursor {
    cursor.push_after(&mut qb, sort); // (column, id) row comparison, values bound (D10)
}
sort.push_order_and_limit(&mut qb, limit); // enum whitelist (D05), fetches limit + 1

let rows: Vec<Customer> = qb.build_query_as().fetch_all(db).await?;
```

A list with a search text runs the two-step hybrid of ADR 0011 inside `begin_list_read`.
Do not filter the search inside one sorted query: the planner may walk the whole sort index
(D10 → List cost).

`sort` is a `Sort<CustomerSort>` from `Sort::parse` and `cursor` an `Option<Cursor>` from
`Cursor::decode` (`platform::pagination`). `Customer` needs `#[derive(sqlx::FromRow)]` for `build_query_as`. Every user value goes through
`push_bind`. `push` only receives `&'static str` from code (D04).

## Batch reads (no N+1, D09)

```rust
sqlx::query_as!(
    OrderLine,
    "SELECT id, order_id, package_id, qty, price FROM order_lines WHERE order_id = ANY($1)",
    &order_ids[..],
)
.fetch_all(db)
.await
```

Group in Rust with a `HashMap<Uuid, Vec<OrderLine>>`.

## Bulk insert

```rust
sqlx::query!(
    "INSERT INTO order_lines (id, order_id, package_id, qty, price)
     SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::uuid[], $4::int4[], $5::int8[])",
    &ids[..], &order_ids[..], &package_ids[..], &qtys[..], &prices[..],
)
.execute(&mut *conn)
.await?;
```

One round-trip for any number of rows. Chunk at a few thousand rows per statement.

## Upsert

```sql
INSERT INTO quota_levels (package_id, session_id, qty)
VALUES ($1, $2, $3)
ON CONFLICT (package_id, session_id) DO UPDATE
SET qty = quota_levels.qty + EXCLUDED.qty, updated_at = now()
```

## Row locks

```sql
SELECT id, status FROM orders WHERE id = $1 AND deleted_at IS NULL FOR UPDATE
```

Use inside a transaction before a decision that depends on the current row. For job queues,
`FOR UPDATE SKIP LOCKED` lets several workers take different rows.
