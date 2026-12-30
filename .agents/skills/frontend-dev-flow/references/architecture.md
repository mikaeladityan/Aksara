# Frontend architecture

Decisions: ADR 0001 (stack), 0005 (one app per identity), 0007 (layout and state owners).

## Folders of an app

```
apps/<app>/
  vite.config.ts              SvelteKit config (adapter, csp, csrf), Vitest projects
  src/env.ts                  every environment variable with its schema (FS13)
  src/hooks.server.ts         request id, session, locals.actor, security headers, handleError
  src/hooks.client.ts         Zod without eval, text of a browser error
  src/params.ts               route parameter matchers
  src/lib/server/             session, API client per request, env, error mapping
  src/lib/components/         shell of this app: sidebar, topbar, navigation
  src/lib/features/<feature>/
    schema.ts                 Zod schemas: forms and URL state
    labels.ts                 enum → Indonesian text
    <feature>.server.ts       calls to the Rust API, permission first
    queries.ts                key factory, query options (fetch /bff/*)
    components/*.svelte
  src/routes/bff/**/+server.ts   JSON endpoints for the query cache
  src/routes/(app)/**            signed-in pages
```

Shared code: `@aksara/ui` holds components and tokens. `@aksara/web-core` holds logic that knows no
identity and no Svelte (error type, formatters, safe redirect, CSP, client IP). Session, navigation,
shell, and routes stay in each app.

## Read path

1. `+page.ts` parses the URL and calls `queryClient.query(options)` with the SvelteKit `fetch`.
2. During SSR, SvelteKit calls the `/bff/*` handler in process. In the browser it is a normal request.
3. The handler checks the session and the permission, calls the API, and returns only the needed fields.
4. The component calls `createQuery` with the same options and reads the same cache.

`+layout.ts` returns `getQueryClient()`: one client per server request, one for the life of a tab, with `enabled: browser`. The server
renders data that `+page.ts` awaited, and starts no query of its own.

## Write path

1. The form posts to a form action in `+page.server.ts`.
2. The action checks the session and the permission, validates, and calls the API.
3. On success, the component shows a toast and invalidates the related keys.
4. On an error, the action returns `fail` with field errors or one form message.

## Why not another way

- **List data in `+page.server.ts`**: each navigation loads again, and the query cache holds a second
  copy.
- **Remote functions**: still experimental. ADR 0007 names them as the trigger for a revisit.
- **A token in the browser**: one XSS bug would leak a session.
- **A store with server data**: it has no expiry, no deduplication, and no invalidation.
