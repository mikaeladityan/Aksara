# 0019 Row level security for Tenant data

Status: Accepted 2026-12-30 (owner). The platform part is implemented. The first Tenant table comes with the Portal.

## Context

Every query on Tenant data filters by the Tenant (S09). One forgotten filter shows the participants of one
Lembaga to another. Tests and reviews find most of these mistakes, not all.

## Decision

- Each table with a `tenant_id` has row level security, `ENABLE` and `FORCE`, with one condition:
  `tenant_id = (SELECT nullif(current_setting('app.tenant_id', true), '')::uuid)`.
- `platform::db::begin_tenant` starts the transaction and sets the Tenant for that transaction only. Without it,
  the table looks empty.
- The filter in the query stays. The policy is the second protection, not the first.
- Every connection of the API and the worker runs as `aksara_app`, also on a developer machine. The process stops at the
  start when its role bypasses the policies or owns a table. A release build also refuses a superuser login.
- A job across Tenants loops over them, one transaction each. No runtime role gets a bypass.
- `audit_logs` is the exception: it mixes platform rows and Tenant rows. Its readers filter in the service.
- `apps/core-api/tests/it/schema_security.rs` reads the catalog of the migrated database and fails on each table,
  policy, grant, or function that opens the protection.

## Consequences

- Each read of Tenant data needs a transaction. A list read sets the Tenant and the settings of ADR 0011 in one
  transaction; the Portal adds that function with its first list.
- A database client that logs in as a superuser sees every row. Support work uses its own audited path.
- A unique index starts with `tenant_id`. Otherwise its error tells one Tenant about a value of another.
- A pooler in transaction mode works, because the setting ends with the transaction.

## Revisit when

- A measurement shows that the policy costs more than its protection is worth.
