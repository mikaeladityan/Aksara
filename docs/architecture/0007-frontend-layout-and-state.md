# 0007 Frontend layout and state owners

Status: Accepted 2026-12-30

## Context

Three apps will share patterns. Without fixed owners, the same data ends up in a query cache, a store,
and a form at once, and the copies drift. On a server, state in a module leaks between users.

## Decision

**Layout.** Feature code lives in `apps/<app>/src/lib/features/<feature>/`. The feature name is the backend
module name below the identity folder: `auth` for `modules/admin/auth`. Svelte components sit in a
`components/` folder. Server-only code sits in `apps/<app>/src/lib/server/` or in a `*.server.ts` file.
Route files stay thin. Endpoints for the browser cache sit in `apps/<app>/src/routes/bff/`.

**State.** Each kind of state has one owner.

| State | Owner |
|---|---|
| Server data | TanStack Query |
| Filter, sort, tab, cursor | URL |
| Form values and form errors | Superforms |
| UI state of one component | `$state` and `$derived` |
| UI state across components (sidebar, theme) | A rune class shared through context |
| Unsent exam answers (later, `apps/exam-web`) | IndexedDB with a resend queue |

**Data path.**

```mermaid
sequenceDiagram
  participant P as +page.ts
  participant Q as QueryClient
  participant B as /bff/* (+server.ts)
  participant A as core-api
  P->>Q: query(options) with the SvelteKit fetch
  Q->>B: same-origin request, cookie only
  B->>A: Bearer token, request id
  A-->>B: DTO or ErrorBody
  B-->>Q: DTO fields, Cache-Control no-store
  Q-->>P: the component reads the same cache
```

- `+layout.ts` returns one `QueryClient` per server request and one per browser tab, with `enabled: browser` (corrected
  2026-12-30: a client made in the load itself splits the cache after the first reload of the layout).
- `+page.server.ts` holds only form actions and redirects.
- A mutation is a form action. After it, only the related queries are invalidated.
- The cache is cleared on sign-out, on session end, and on an account change.

## Consequences

- One extra hop inside the web server during SSR. SvelteKit calls its own endpoint in process.
- Search text with a name or an email goes in a POST body, so it reaches no URL, history, or access log.

## Revisit when

- SvelteKit remote functions become stable: they could replace the `/bff/*` endpoints.
