# 0005 One web app per identity

Status: Accepted 2026-12-30

## Context

Three identities use Aksara (`docs/product-context.md` → Identity boundaries). One app for all would
share one origin, one cookie jar, one CSP, and one deploy. A bug in a public screen could then reach an
admin session.

## Decision

- `apps/admin-web` (Internal Admin), `apps/portal-web` (Portal), and `apps/exam-web` (Participant). Each
  is a SvelteKit BFF with its own origin, cookie, CSP, and deploy. Only the first is built now.
- Shared packages: `@aksara/ui` (presentation, design tokens), `@aksara/web-core` (BFF logic that knows
  no framework and no identity), `@aksara/api-client` (generated types).
- Direction: apps → `ui` → `web-core` → `api-client`. No package imports an app, and no app imports an app.
- The API serves one route group per identity, `/admin/*` and `/portal/*`. A token of one audience is
  401 on the other group.

```mermaid
flowchart LR
  A[Admin browser] --> AW["apps/admin-web :5184"] -->|/admin/*| C[apps/core-api]
  P[Portal browser] --> PW["apps/portal-web (planned)"] -->|/portal/*| C
  E[Participant browser] --> EW["apps/exam-web (planned)"] --> X["apps/exam-api (planned)"]
```

## Consequences

- Auth, session, navigation, shell, and routes stay in each app, also when two apps look alike.
- A change in a shared package runs the tests of every app that uses it.

## Revisit when

- Admin must run on a private network. Then the admin routes become a second API binary.
