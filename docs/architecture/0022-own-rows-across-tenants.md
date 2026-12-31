# 0022 An account reads its own rows across Tenants

Status: Accepted 2026-12-31 (owner). Implemented with the module `lembaga`, stage 1.

## Context

Row level security shows the rows of one Tenant only (ADR 0019). A person belongs to several Lembaga, and must see the list of them and the own open
invitations before one Lembaga is active. Without another path, both lists are empty.

## Decision

- `portal_members` and `portal_invitations` get a second policy, for `SELECT` only. A member row is visible to its own account
  (`app.account_id`). An invitation is visible to the account with its email (`app.account_email`).
- `platform::db::begin_account` starts a transaction and sets both values from the session, never from the request. It sets no Tenant.
  One other caller exists: when a member becomes Pemilik, the service counts the seats of that member. It takes the account from a row of the own Lembaga,
  reads only the seat numbers, and answers only `owner_limit`.
- A write still needs `begin_tenant`. The account path finds the Tenant of an own row, and the write then runs in that Tenant.
- `schema_security.rs` and `check-migrations` accept these two conditions on these two tables only. Every other policy stays the Tenant condition.
- `check-migrations` also accepts one unique key that does not start with `tenant_id`: `(account_id, owner_slot)` of `portal_members`. It is a limit of the
  account, and its error names no Lembaga.
- The filter in the query stays, as in ADR 0019.
- `tenants` has no `tenant_id`, so it has no policy. The service reads it only by an id that comes from an own membership, an own invitation, or the
  deletion job.

## Alternatives

| Option | Why not |
|---|---|
| A `SECURITY DEFINER` function | `FORCE` also binds the table owner, so the function sees no row without a role that bypasses the policies |
| A copy of the memberships in a table without a policy | Two places for one right. A lost update gives access to a former member |

## Consequences

- An attacker with one session sees only what that person may see.
- A third table with such a policy needs a change of this ADR.

## Revisit when

- Another module needs a list across Tenants, for example the registrations of a participant.
