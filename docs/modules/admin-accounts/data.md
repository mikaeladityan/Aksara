# Admin accounts — Data

Source of truth after migration: `apps/core-api/migrations/`. The tables belong to admin-auth
(`../admin-auth/data.md`). This module owns the columns and rules below.

## Model

The organization tables are in [admin-organization](../admin-organization/data.md). An `admin_accounts` row points at one `admin_roles` row (`role_id`, `RESTRICT`).

## Tables

| Table | Owned here | Key constraints | Indexes | Status |
|---|---|---|---|---|
| `admin_accounts` | `role_id`, `password_reset_required`, `version`; constraint trigger `admin_accounts_super_admin_guard` | `CHECK (version >= 1)` | `(status, role_id)` for the BR6 count and the list filter; trigram GIN on `name` and `email`; `(name, id)` and `(created_at, id)` for the sort keys (ADR 0011) | implemented |

The runtime role has no `DELETE` on this table. The grants test is `apps/core-api/tests/it/admin_grants.rs`.

## Normalization

`admin_accounts` has the determinants `id` and `email`; every other column describes this Account (BCNF). No derived value is stored: "live session count" and "is the last Super Admin"
are computed by query.

## Delete strategy (D11)

An Account is never deleted; `suspended` is its end state, and audit rows point at the id.

## Data rules

- Constraint trigger `admin_accounts_super_admin_guard` (D13): `AFTER UPDATE OF status, role_id, password_reset_required OR DELETE`, `DEFERRABLE INITIALLY DEFERRED`. It takes the Super
  Admin lock and repeats the BR6 count at commit, so a raw write fails too.
- `password_reset_required` is cleared only by `POST /admin/me/password` of the same Account.
- The BR6 count runs inside the transaction, after `pg_advisory_xact_lock` with the module key and the `FOR UPDATE` lock of the target row:

  ```sql
  SELECT count(*) FROM admin_accounts a
    JOIN admin_roles r ON r.id = a.role_id
    JOIN admin_positions p ON p.id = r.position_id
  WHERE a.status = 'active' AND NOT a.password_reset_required AND p.is_system
  ```
- A create or a move locks the Division row of the target Role before it reads the status, so it cannot race with a hide.
- `name ILIKE … OR email ILIKE …` on one table gives a `BitmapOr` of the two trigram indexes (S22, ADR 0011). `pg_trgm` is a trusted extension.

## Version (BR19, BR24, D12)

- `version` is 1 at create and adds 1 on a change of name, email, Role, or status. The sign-in columns, the password, the MFA, and the sessions add nothing.
- The write is one `UPDATE ... WHERE id = $1 AND version = $sent`, after the row lock and the service comparison. Zero rows is 409 `stale_version`.

## Migrations (D01)

| Name | Adds | Status |
|---|---|---|
| `20261230110000_create_admin_org` | Divisions, Positions, Roles, keys, the guard of the system records | implemented |
| `20261230110001_create_admin_accounts` | Accounts with `role_id` and `version`, the Super Admin guard | implemented |
| `20261230110003_admin_search_indexes` | `pg_trgm` and the search indexes | implemented |
