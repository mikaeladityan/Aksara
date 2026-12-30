# Admin auth — Data

Source of truth after migration: `apps/core-api/migrations/`. This file shows the model and the
decisions. No table here is Tenant-owned. All tables use the prefix `admin_` so they never mix
with Portal or Exam tables (`docs/product-context.md`).


## Model

```mermaid
erDiagram
    ADMIN_ROLES ||--o{ ADMIN_ACCOUNTS : "held by"
    ADMIN_ACCOUNTS ||--o{ ADMIN_SESSIONS : "owns"

    ADMIN_ACCOUNTS {
        uuid id PK "v7"
        uuid role_id FK
        text email UK "lower case, max 254"
        text name "1 to 120 chars"
        text password_hash "Argon2id PHC string"
        admin_account_status status "active or suspended"
        smallint failed_login_count "default 0"
        timestamptz locked_until "nullable"
        timestamptz password_changed_at
        timestamptz last_login_at "nullable"
        timestamptz created_at
        timestamptz updated_at
    }
    ADMIN_SESSIONS {
        uuid id PK "v7, the token sid"
        uuid account_id FK
        inet ip "nullable"
        text user_agent "nullable, 500 max"
        timestamptz created_at
        timestamptz last_seen_at
        timestamptz expires_at "absolute limit"
        timestamptz revoked_at "nullable"
    }
```

`audit_logs` (existing) records every change by `actor_id` with no foreign key. It is not part
of this model. Divisions, Positions, Roles, and their keys are in [admin-organization](../admin-organization/data.md).

## Tables

| Table | Purpose | Key constraints | Indexes | Status |
|---|---|---|---|---|
| `admin_accounts` | Login identity and auth state | `UNIQUE (email)`; `CHECK (email = lower(email))`; FK to the Role `RESTRICT`; `CHECK failed_login_count >= 0`; hash starts with `$argon2id$` | `(role_id)` for the FK | implemented |
| `admin_sessions` | Revocable session; its id is the token `sid` | FK to account `ON DELETE CASCADE`; `CHECK expires_at > created_at`; `CHECK last_seen_at >= created_at`; `CHECK revoked_at IS NULL OR revoked_at >= created_at` | `(account_id, created_at)` for list, trim, and FK; `(expires_at)` and partial `(revoked_at) WHERE revoked_at IS NOT NULL` for the two purge conditions | implemented |

## Normalization

Each table has one key. Every other column depends on that whole key and on nothing else.

| Table | Determinants | Check | Form |
|---|---|---|---|
| `admin_accounts` | `id`, `email` | The Role is reached by `role_id` only. Lockout fields depend on the Account only | BCNF |
| `admin_sessions` | `id` | No Account attribute is copied | 3NF |

One stored derived value is deliberate: `admin_sessions.expires_at` equals `created_at` plus the
absolute limit. A later change of the limit must not change sessions that already exist.

## Production rules

Types and constraints:
- Ids are UUID v7, made in Rust (`Uuid::now_v7()`, D07). Inserts follow time order, so the B-tree
  stays compact.
- Time is `TIMESTAMPTZ`. `ip` is `inet`. `status` is a native enum `admin_account_status`, like
  `idempotency_status`. The down migration drops it (D01).
- A client value has a length `CHECK` in the table: `user_agent` at most 500 characters, `name` at
  most 120, `email` at most 254. The service truncates `user_agent` before the insert.
- Email is stored lower case. The `CHECK` stops a writer that forgets to lower it.
- Permission keys are text from the code enum `Permission`. There is no key table: it would copy
  the enum and go stale. An unknown key is ignored on load, so the result is fail-closed (D13).
- A system Role (its Position has `is_system`) has no permission rows. The loader gives it `Permission::ALL`. At least one active Account must stay on it (admin-accounts BR6).

Writes and time:
- Compare session time with the database clock (`now()`), never with the clock of an API
  instance. Skew between instances then cannot extend a session.
- The idle update is one conditional statement:
  `UPDATE admin_sessions SET last_seen_at = now() WHERE id = $1 AND last_seen_at < now() - interval '1 minute'`.
- `failed_login_count` and `locked_until` change by one conditional `UPDATE` (D12).
- Login locks the `Account` row (`SELECT ... FOR UPDATE`) while it trims sessions above 10 (BR14).
  One lock order: `admin_accounts`, then `admin_sessions`.
- Login and the password change run Argon2 before the transaction, with no row lock and no
  pooled connection held (S22). Under the lock they check the row again: status, lock, and
  `password_changed_at`. A rehash keeps `password_changed_at`, so it is not a password change.
  The rehash writes only while the stored hash is still the one the login verified.
- The create-admin command writes the system Division, Position, and Role, the first normal Positions, and the Account in one transaction (D03). Migrations hold no data.

Hot path and storage:
- Every request runs one query that loads the session, Account, Role, and its permission keys
  (`array_agg` over the primary key of `admin_role_permissions`: five index lookups, no scan).
  A session not seen for a minute adds one `UPDATE` of `last_seen_at`. A test asserts one statement
  for 1 and for 20 permission keys (T09).
- `last_seen_at`, `failed_login_count`, `locked_until`, and `last_login_at` are not indexed.
  The updates can then be HOT (heap-only). Set `fillfactor = 80` on `admin_sessions` and `90` on
  `admin_accounts`.
- Set a low autovacuum scale factor on `admin_sessions` (0.05). It is the only table with
  steady churn.
- No partitioning and no cache. The table holds a few admins and at most 10 live sessions each.
  Revisit only if a measurement shows a cost.

Privileges (S17 pattern, `audit_logs` migration):
- Two roles. The owner role runs migrations (`migrate` binary) and owns every table. The runtime
  role `aksara_app` owns nothing. A table owner bypasses table privileges, so the grants below
  protect nothing if the runtime role is the owner.
- Grants to `aksara_app`, in each migration:

| Table | Grants |
|---|---|
| `admin_divisions`, `admin_positions` | `SELECT`, `INSERT`, `UPDATE` of the columns that the code writes |
| `admin_accounts` | `SELECT`, `INSERT`, `UPDATE` of every column except `id` and `created_at` |
| `admin_sessions` | `SELECT`, `INSERT`, `DELETE` (the purge job), `UPDATE` of `last_seen_at` and `revoked_at` |
| `admin_mfa_credentials` | `SELECT`, `INSERT`, `DELETE` (the MFA reset), `UPDATE` of every column except `account_id` |
| `admin_mfa_recovery_codes` | `SELECT`, `INSERT`, `DELETE` (the renewal), `UPDATE` of `used_at` |

- No `TRUNCATE` on any table. `DELETE` only where the table above names it. D11 "never" for the rest.
- A grant test per S17 checks two things where the role exists: `aksara_app` is not the owner
  (`pg_tables.tableowner`), and the table and column privileges match the table above (migration `20261230130000`). The migration
  skips the grants when the role does not exist.

## Delete strategy (D11)

| Table | Strategy | Retention | Reason |
|---|---|---|---|
| `admin_sessions` | hard delete | purge when `expires_at` or `revoked_at` is older than 30 days; scheduled job, same pattern as `idempotency::purge_expired` | Short-lived; history is in `audit_logs` |
| `admin_mfa_credentials`, `admin_mfa_recovery_codes` | hard delete by an MFA reset or a renewal | none | A removed factor must not work again; history is in `audit_logs` |
| `admin_accounts` | never in this module (`status = suspended`) | none | Audit rows reference the id. The admin-accounts module owns the lifecycle |
| `admin_divisions`, `admin_positions`, `admin_position_permissions` | never in this module | none | Managed by admin-accounts |

## Migrations (D01)

| Name | Creates | Status |
|---|---|---|
| `20261230110000_create_admin_org` | Divisions, Positions, Roles, and Role keys | implemented |
| `20261230110001_create_admin_accounts` | enum `admin_account_status`, `admin_accounts` | implemented |
| `20261230110002_create_admin_sessions` | `admin_sessions` and its indexes | implemented |
| `20261230140000_create_admin_mfa` | `admin_mfa_credentials` (encrypted secret, `key_id`, `confirmed_at`, `last_used_step`) and `admin_mfa_recovery_codes` (hash, `used_at`) | implemented |

Every migration is reversible.
