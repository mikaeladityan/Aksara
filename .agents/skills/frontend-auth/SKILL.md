---
name: frontend-auth
description: 'Frontend session: hooks.server.ts, session and MFA cookies, requireActor, layout guards, sign-in and sign-out, session end, safeRedirect. Use for login, logout, or cookie work. For permission checks use rbac.'
---

# Frontend — Session and Permission

Permission checks: `rbac`. Rules: FA07, FS01, FS02, FS04, FS07, FS08, FS11, FS12. Business rules: `docs/modules/admin-auth/README.md`.
Each app owns its auth code. Never share it between apps (ADR 0005).

## Cookies

| App | Session cookie | Other |
|---|---|---|
| `apps/admin-web` | `__Host-admin-session` | `__Host-admin-mfa`, 5 minutes, only between password and code |

Attributes: `httpOnly`, `secure`, `sameSite: "lax"`, `path: "/"`, no `domain`, lifetime of the API
expiry. Only `src/lib/server/session.ts` reads or writes them.

## Request

`hooks.server.ts`, in this order:

1. Make the request id. Set the security headers and `Cache-Control: no-store`.
2. Read the session cookie. Make `event.locals.api` with the token, the request id, and the client IP.
3. Load the actor lazily, at most once per request, with `GET /admin/me`.
4. A 401 clears the cookie.

The client IP comes from `event.getClientAddress()`. The server settings `ADDRESS_HEADER` and `XFF_DEPTH` make it right behind a
proxy (`docs/conventions/operations.md` → Web app server). Never read a client header yourself.
Import `Handle` and `HandleServerError` from `@sveltejs/kit/hooks`.

## Checks

| Place | Check | Kind |
|---|---|---|
| `/bff/*` handler, form action, `<feature>.server.ts` | `await requireOperation(event, operation)` or `requireActor(event)` | security |
| `(app)/+layout.server.ts` | no actor → `/login`; password change or MFA due → `/account` | UX |
| `+page.server.ts` load | the operation that fills the page, else the 403 page | UX |
| component | `can(actor, operation)` hides an action | UX |

SvelteKit runs an action and an endpoint without the layout load. So only the first row protects data,
and the Rust API checks again.

## Sign-in, sign-out, session end

- Sign-in is a public form action. It sends the BFF secret and the client IP, writes the cookie, and
  returns no token. All failures show one text.
- After sign-in the target goes through `safeRedirect` (FS04). It checks its result again: the URL parser turns
  `/.//evil.test` into another site.
- Sign-out revokes the session, clears the cookie also when the API fails, clears the query cache, and
  opens `/login`.
- A dead session clears the cache and opens `/login?reason=ended&redirect=<page>`.
- One tab can see two accounts. `useAccount(client, id)` in the load of `(app)/+layout.ts` and of the sign-in page clears the query
  cache when the account changes, before a page reads it.
- Another tab signs out or changes the account: the next 401 or a new actor id clears the cache.
- Sign-out and an account change close the tab channel and every stream (`live-updates`).

## Check

- [ ] Each new handler and action has a test without a session and one without the key (FQ04).
- [ ] The page data holds only the actor name, email, flags, and permission keys.
- [ ] No key is written by hand (FS12, `rbac`).
- [ ] A hidden action still fails when it is posted by hand.
