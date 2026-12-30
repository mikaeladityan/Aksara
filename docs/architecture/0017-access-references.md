# 0017 One key covers one task

Status: Accepted 2026-12-30 (owner). Implemented in the API and in `packages/api-client`; the screens follow.

## Context

A form of module A often needs a choice from module B. When the choice comes from the list endpoint of B,
the user also needs the read key of B. Roles then collect keys that nobody meant to give, and the page of
B opens with them. The Account form had this problem: its choice of a Role needed `admin_org:read`.

## Decision

- A key covers a whole task. Each key lists the references (choices of other modules) that the task needs, in
  the permission registry.
- Module B offers one options endpoint per reference. It answers `id`, `label`, and `hint` only. A caller
  passes with a key that lists the reference, or with the read key of B.
- A save checks the chosen id again. The page and the full data of B stay closed.
- Keys per module: `read`, `write`, and one key per sensitive action. No key per button.
- Each API operation documents its key as `x-permission`. The client build makes a typed map from it, and the
  frontend asks for the operation. So the backend is the only place that names a key for an endpoint.

The pattern is known as indirect permission: Microsoft, "Permissions on Database Objects",
<https://learn.microsoft.com/en-us/dynamics365/business-central/dev-itpro/developer/devenv-permissions-on-database-objects>.

## Consequences

- A new key does not compile until its references are listed.
- A caller can read the names behind a reference. A reference to people needs a reason in the module README.
- The permission editor can show which choices a key opens.

## Revisit when

- A customer needs own roles in the Portal (ADR 0015): the same registry then feeds their editor.
