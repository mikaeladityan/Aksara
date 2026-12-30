# Admin organization — Data

Status: implemented. Source of truth after the migration: `apps/core-api/migrations/`.

```mermaid
erDiagram
    ADMIN_DIVISIONS ||--o{ ADMIN_DIVISIONS : "parent of"
    ADMIN_DIVISIONS ||--o{ ADMIN_ROLES : "has"
    ADMIN_POSITIONS ||--o{ ADMIN_ROLES : "level of"
    ADMIN_ROLES ||--o{ ADMIN_ROLE_PERMISSIONS : "grants"
    ADMIN_ROLES ||--o{ ADMIN_ACCOUNTS : "held by"

    ADMIN_DIVISIONS {
        uuid id PK
        uuid parent_id FK "null at the top"
        text name
        admin_org_status status "active or inactive (hidden)"
        bool is_system
        int version
    }
    ADMIN_POSITIONS {
        uuid id PK
        text name
        int rank "null for a system Position"
        bool is_cross_division
        bool is_system
        int version
    }
    ADMIN_ROLES {
        uuid id PK
        uuid division_id FK
        uuid position_id FK
        int version
    }
    ADMIN_ROLE_PERMISSIONS {
        uuid role_id PK, FK
        text permission_key PK
    }
```

## Constraints

| Table | Constraint |
|---|---|
| `admin_divisions` | parent FK `RESTRICT`; `parent_id <> id`; unique (`parent_id`, `lower(name)`) `NULLS NOT DISTINCT`; `version >= 1` |
| `admin_positions` | unique `lower(name)`; unique `rank`, deferrable; `is_system` exactly when `rank` is null; `rank >= 1` |
| `admin_roles` | unique (`division_id`, `position_id`); both FKs `RESTRICT` |
| `admin_role_permissions` | FK `CASCADE`; key format check; no row for a system Role |

A trigger refuses an update or a delete of a system row (OR8). `aksara_app` gets `DELETE` on these four tables, and `INSERT` without the column `is_system`; it cannot make a Role
of a system Position. `create-admin` therefore connects as the owner of the tables, not as `aksara_app`.

Each table is in BCNF. The name of a Role, the Account counts, and the path of a Division are computed, never stored.

## Delete strategy (D11)

Hard delete of an unused row (OR4). The audit payload keeps the values. No soft delete and no archive: a hidden Division is a state, not a deleted row.
