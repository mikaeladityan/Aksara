# <Module name> — Data

Source of truth after migration: `apps/core-api/migrations/`. This file shows the model and the
decisions, not every column type.

## Model

```mermaid
erDiagram
    ORDERS ||--o{ ORDER_LINES : contains
    ORDERS {
        uuid id PK
        uuid outlet_id FK
        text status
    }
```

## Tables

| Table | Purpose | Key constraints | Indexes | Status |
|---|---|---|---|---|
| `orders` | <purpose> | `UNIQUE (outlet_id, number)` | `(outlet_id, created_at)` | planned |

## Normalization

One row per table (`backend-database/references/schema-design.md` §1). Name the reason of each
stored derived value.

| Table | Determinants | Check | Form |
|---|---|---|---|
| `orders` | `id`, `(outlet_id, number)` | <what each column depends on> | BCNF |

## Reference check

Only when another schema was a reference (`backend-database/references/schema-design.md` §7). Delete this section otherwise.

| Reference element | Decision | Reason |
|---|---|---|
| <table or column, with `path:line`> | kept \| changed \| not taken | <does this feature read it?> |

## Delete strategy (D11)

| Table | Strategy | Archive / retention | Reason |
|---|---|---|---|
| `orders` | soft delete | `orders_deleted`, purge after <n> days | <reason> |

## Data rules

- <invariant the DB enforces, for example a CHECK or a foreign key>
