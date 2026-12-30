# 0006 Backend module layout by identity

Status: Accepted 2026-12-30

## Context

The API serves more than one identity. A flat `modules/<feature>/` hides which identity a module
serves, and two identities both need a module named `auth`.

## Decision

- `apps/core-api/src/modules/admin/<feature>/` serves `/admin/*`.
- `apps/core-api/src/modules/portal/<feature>/` serves `/portal/*` (planned).
- A domain module that both identities use lives at `apps/core-api/src/modules/<feature>/`. It has a service and
  a repository, and no route. Each identity folder exposes it with thin handlers under its own route group, so
  a token of one identity never reaches a route of the other (S20).
- `crates/platform` is the platform layer. It holds no business table and no `XxxService`.

```mermaid
flowchart TD
  ADM["modules/admin/*"] --> DOM["modules/&lt;feature&gt; (domain)"]
  POR["modules/portal/*"] --> DOM
  ADM --> PL["crates/platform"]
  POR --> PL
  DOM --> PL
```

- An identity folder may call the service of a domain module (A02). A domain module never imports from
  an identity folder. The two identity folders never import each other.
- A placeholder such as `modules/<feature>/` in a rule or skill means the path below `modules/`:
  `admin/auth`, `portal/auth`, or a domain module.
- Wire and storage names keep the docs name: the audit action `admin_auth.login`, the queue
  `admin_auth.mail`, the Redis key `admin_auth:*`. A rename breaks stored rows and queued jobs.

## Consequences

- A new module answers one more question: which identity, or both.
- OpenAPI schema names and operation ids are global. A name that repeats gets an identity prefix.

## Revisit when

- A module becomes its own crate, or a further identity appears in this API.
