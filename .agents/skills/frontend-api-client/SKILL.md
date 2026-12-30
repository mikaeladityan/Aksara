---
name: frontend-api-client
description: 'Frontend contract and BFF layer: regenerate api-client from openapi.json, <feature>.server.ts calls to the Rust API, /bff/* endpoints, ApiError mapping, fields sent to the browser. Use when frontend needs backend data, a DTO changed, or types are stale — "panggil endpoint X", "kontrak API berubah".'
---

# Frontend — Contract and BFF Layer

Rules: FA02, FA04, FD01–FD03, FD06, FS01, FS06, FS10. Read `frontend-dev-flow` first.
Working code: `../frontend-dev-flow/templates/app/src/lib/server/` and `src/hooks.server.ts` there.

## 1. Regenerate the contract

```bash
bun turbo run openapi --filter=core-api                  # writes openapi.json, commit it
bun turbo run build --filter=@aksara/api-client          # writes schema.d.ts and operations.ts, never commit or edit them
```

A type error after this step is a real contract change. Fix the caller.

## 2. Call the API in `<feature>.server.ts`

```ts
import { requireOperation } from "#lib/server/permission.ts";
import { unwrap } from "#lib/server/api-error.ts";
import type { RequestEvent } from "@sveltejs/kit";

export async function listDivisions(event: RequestEvent, query: DivisionSearch) {
    await requireOperation(event, "GET /admin/divisions");
    const page = unwrap(await event.locals.api.GET("/admin/divisions", { params: { query } }));
    return {
        items: page.items.map(({ id, name, status, version, position_count }) => ({
            id, name, status, version, position_count,
        })),
        next_cursor: page.next_cursor,
    };
}
```

- The permission check is the first statement. It names the operation; the key comes from the contract (FS12,
  `rbac`). A self-service call uses `requireActor(event)`.
- `event.locals.api` is made per request in `hooks.server.ts` with the token and the request id. Never
  make a client in a module.
- `unwrap` maps the error once: 401 clears the cookie and ends the session, 404 becomes `error(404)`,
  all others become `ApiError` with status, code, and field details. A 5xx or a network failure gets the
  generic text; the server logs the cause with the request id.
- Return named fields. Never spread the API answer.
- Independent calls run in `Promise.all`. A call per row is a missing batch endpoint in the backend.

## 3. Expose a read as `/bff/*`

```ts
// src/routes/bff/divisions/+server.ts
export const GET: RequestHandler = async (event) => {
    const query = divisionListSearch.parse(Object.fromEntries(event.url.searchParams));
    return Response.json(await listDivisions(event, query), {
        headers: { "cache-control": "no-store" },
    });
};
```

- A search text that can hold a name or an email uses `POST` with a JSON body (FS11).
- `/bff/*` answers errors as JSON `{ status, code, message, requestId }`. No handler builds it: it throws, and `handleError` in
  `hooks.server.ts` maps an `ApiError` to its status, a `ZodError` to 400, and the rest to a 500 with the generic text. The request
  needs `accept: application/json`; `bffQuery` sends it. A `/bff/*` route never redirects.
- An S11 mutation forwards the `Idempotency-Key` of the form (FS10).
- A file or an export streams the API answer through, with its content type and file name.
- An SSE route: `.agents/skills/live-updates/references/sse-frontend.md`.

## 4. Check

- [ ] `requireOperation` names each operation that the function calls.
- [ ] Tests: no session, no key, mapped 404, 409, 422, and 500, and the number of API calls.
- [ ] No token, cookie, or unused field in the answer.
