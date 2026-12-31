# Frontend SOP — Rule Index

Binding rules for the web apps under `apps/`, and for `packages/ui`, `packages/web-core`, and
`packages/api-client`. Skills, plans, and reviews cite the ID. Backend IDs are in
`backend-dev-flow/references/rules.md`; every frontend ID starts with `F`.

- **MUST** / **MUST NOT**: hard rule. A violation is a Critical finding.
- **SHOULD**: default. Deviate only with a code comment that gives the reason.
- **Enforced by**: `compiler` (`svelte-check`), `lint` (`bun run lint:web`), `build` (SvelteKit refuses server code in the client),
  `verify` (`frontend-verify`, with the grep id), `test`, or `review`.

**Server code** means `src/lib/server/**`, `*.server.ts`, `+server.ts`, `+page.server.ts`,
`+layout.server.ts`, and `hooks.server.ts`.

## FA — Architecture

| ID | Rule | Enforced by |
|---|---|---|
| FA01 | MUST put feature code in `src/lib/features/<feature>/`, named like the backend module below its identity folder. Components sit in `components/`. Route files stay thin: URL parsing, prefetch, form action wiring, and the page component | verify 6i, review |
| FA02 | MUST call the Rust API only from server code. The browser never calls it and never holds a token. No proxy that exposes it | build, verify 6e |
| FA03 | MAY import another feature's schema, labels, queries, and components. MUST keep the dependencies acyclic | verify 6j |
| FA04 | MUST keep the direction: `schema.ts`, `labels.ts` → `<feature>.server.ts` → `+server.ts` and form actions; `schema.ts` → `queries.ts` → routes and components. A component never imports server code | build, review |
| FA05 | MUST import across folders with `#lib/...` and the file extension (`#lib/query/bff.ts`): SvelteKit 3 does not guess it. No `$lib`, no `../../` across features | lint, verify 6l |
| FA06 | MUST use TanStack Query as the only client cache of server data. Keys come from the key factory in `queries.ts` | lint (key), review |
| FA07 | MUST NOT keep request or user data in a module: no module-level `let`, `$state`, `Map`, or `QueryClient`. The server shares a module between all users. Use `event.locals`, context, or the per-request client. One exception: the `QueryClient` of the tab, made only when `browser` is true | verify 6o, review |
| FA08 | SHOULD keep a component under 300 lines. Split by responsibility | review |

## FT — TypeScript and Svelte

| ID | Rule | Enforced by |
|---|---|---|
| FT01 | MUST NOT use `any`, `as unknown as X`, `@ts-ignore`, or a bare `@ts-expect-error`. A needed cast carries `// reason: ...` | lint, review |
| FT02 | MUST take API types from `@aksara/api-client`. Never write a DTO type by hand | review |
| FT03 | MUST narrow unknown data (error details, `JSON.parse`, `localStorage`, IndexedDB) with Zod `safeParse` | review |
| FT04 | MUST write Svelte 5 runes: `$props`, `$state`, `$derived`, snippets, and event attributes (`onclick`). `{@attach}` and `class={[...]}` replace `use:` and `class:`. No legacy syntax, no `svelte/store` | lint, verify 6l |
| FT05 | MUST NOT use `$effect` to derive state, copy state, or fetch. Use `$derived`, an event handler, or a query. `$effect` serves an external system only (DOM API, subscription), and returns its cleanup | review |
| FT06 | MUST type props with a `Props` type. A callback prop is named `onX` | compiler, review |
| FT07 | MUST NOT add a state library. Shared UI state is a class with runes in a `.svelte.ts` file, created in a layout and passed by context | lint, review |
| FT08 | MUST key a data `{#each}` with the data id. Never the index | lint |

## FD — Data and contract

| ID | Rule | Enforced by |
|---|---|---|
| FD01 | MUST regenerate `packages/api-client` from `openapi.json`. Never edit `schema.d.ts` | verify |
| FD02 | MUST return only the fields that the page uses. The result of a load, an action, or an endpoint is visible in the browser. Never a token, `event.locals`, or a raw API answer | review |
| FD03 | MUST map every API result in server code: 401 ends the session, 404 is `error(404)`, other errors become `ApiError`. `handleError` in `hooks.server.ts` is the one place that turns an `ApiError` into a status and a text. Never ignore `error` | test, review |
| FD04 | MUST keep list state in the URL, parsed by a Zod schema whose fields fall back with `.catch()`. Mode `paged` keeps the cursor there too; the infinite modes do not | test, review |
| FD05 | MUST refresh through TanStack Query: after a mutation, invalidate only the related keys. Clear the whole cache on sign-out, session end, account change, and Tenant switch. A Superforms form sets `invalidateAll: false`: its default runs every load again. Each feature sets `staleTime` (default 30 s). Use `queryClient.query`; the `ensure*`, `fetch*`, and `prefetch*` methods are deprecated | lint, verify 6d, review |
| FD06 | MUST run independent API calls in parallel. MUST NOT call the API in a loop | test, review |
| FD07 | MUST treat `+page.ts` and `+layout.ts` as code of both sides. They call `queryClient.query` with the SvelteKit `fetch`. `+page.server.ts` holds form actions and redirects, not list data | build, review |
| FD08 | MUST format dates, numbers, and money through `@aksara/web-core` with `id-ID` and `Asia/Jakarta`, so server and browser render the same text | review |
| FD09 | MUST NOT calculate money with `number`. Show the value of the API | review |
| FD10 | MUST tell the other tabs of the browser which query keys changed after a mutation, through the shared tab channel. The message holds the account id and keys, never data. A message of another account means a new sign-in: the tab loads again | test |
| FD11 | MUST watch the record of an open edit form: a new `version` shows the banner of DS-M09 and keeps the draft. A list or a detail without a draft refreshes by itself | test |
| FD12 | MUST use SSE only for the screens that `ui.md` names (job progress, proctor view), with polling as the fallback. An event only triggers a read | review |
| FD13 | MUST repeat a query only after a lost network. An answer of our server (403, 404, 504) is final: `retry` checks for `BffError` | test |

## FF — Forms

| ID | Rule | Enforced by |
|---|---|---|
| FF01 | MUST build a form with Superforms and one Zod 4 schema in the feature's `schema.ts`. The form action and the client validate with that schema | review |
| FF02 | MUST check each schema against the generated type with `satisfies z.ZodType<...>` | compiler |
| FF03 | MUST use the DTO field names (snake_case). No rename layer | review |
| FF04 | MUST NOT use `z.coerce.*`. Superforms converts form data; the URL schema falls back with `.catch()` | lint |
| FF05 | MUST validate again in the form action, after the permission check. Client validation is UX only | test, review |
| FF06 | MUST map API errors: 422 details to fields, 409 and 403 to a form message, 5xx to the generic message | test, review |
| FF07 | MUST mutate through a form action (POST). Exception: a mutation without a form, such as exam autosave, uses a POST `/bff/*` endpoint with `createMutation` | review |
| FF08 | MUST confirm an action that ends access or destroys data with `AlertDialog`. A link or a GET never mutates | review |

## FU — UI and accessibility

| ID | Rule | Enforced by |
|---|---|---|
| FU01 | MUST use the components of `@aksara/ui` (shadcn-svelte on Bits UI). No native select, date, dialog, checkbox, or raw button and table in a feature. Data tables use TanStack Table v9 through the shared `DataTable` | verify 6c |
| FU02 | MUST use semantic color tokens only | verify 6a, 6b, 6k |
| FU03 | MUST build mobile-first and full width. The page never scrolls sideways (DS-L01, DS-L05) | browser review |
| FU04 | MUST show loading, empty, error, and no-permission states for every data view (DS-M08) | test, review |
| FU05 | MUST make every control reachable by keyboard with an accessible name. A dialog and a sheet have a title | compiler (a11y warnings), review |
| FU06 | MUST NOT sort, filter, or page API data in the browser. The table changes the URL | review |
| FU07 | MUST map enum values in `labels.ts` with `satisfies Record<..., string>`, so a new value fails the check | compiler |
| FU08 | MUST write UI text in Indonesian. Code, comments, and logs are English | review |
| FU09 | MUST give each page its own `<title>`: a screen reader announces it after a navigation. A `goto` for a filter uses `reset: false`, so the focus stays | browser run, review |
| FU10 | MUST pass an axe check (WCAG 2.2 AA) in the UAT run of each screen, in both themes. A target is at least 24 × 24 px | browser run |

## FS — Security

| ID | Rule | Enforced by |
|---|---|---|
| FS01 | MUST check the session and the permission in every `/bff/*` handler and every form action. A layout guard, a hidden button, and a load function are UX only: SvelteKit runs an action and an endpoint without them. Exception: a self-service call on the own rows needs the session only | test, review |
| FS02 | MUST keep the session in an httpOnly, Secure, SameSite=Lax `__Host-` cookie, read and written only in server code. Never in browser storage, a URL, or page data | verify 6f, review |
| FS03 | MUST NOT use `{@html}` without an approved allowlist sanitizer. MUST NOT put user data into `href` or `src` without a scheme check | lint, verify 6m, review |
| FS04 | MUST pass a redirect target through `safeRedirect`: same-origin relative path only | test |
| FS05 | MUST NOT expose a secret. Server code reads `$app/env/private`. A public variable holds nothing secret | build, review |
| FS06 | MUST show a generic text for unknown errors and 5xx. Log the real error once on the server with the request id | test, review |
| FS07 | MUST keep the SvelteKit origin check on. A mutating endpoint accepts only same-origin requests | review |
| FS08 | MUST set the CSP and the security headers in SvelteKit config and `hooks.server.ts`. A page with a form never sends `no-referrer`: use `strict-origin` to hide a path (L009). Private pages and `/bff/*` answers send `Cache-Control: no-store` | test, review |
| FS09 | MUST NOT send a price, total, score, owner, Tenant, or permission from client state to the API. A client id is validated with `z.uuid()`; the API checks its scope | review |
| FS10 | MUST send one `Idempotency-Key` per form instance for each S11 mutation. A retry reuses it. A new form gets a new one | test |
| FS11 | MUST keep personal data out of URLs, logs, and error reports. A search text that can hold a name or an email travels in a POST body | test, review |
| FS12 | MUST ask for an operation, not for a key: `requireOperation(event, "POST /admin/accounts")`, `can(actor, "POST /admin/accounts")`. The map comes from the contract (H08). No key text in frontend code, except the labels of the permission editor | verify 6p, test |
| FS13 | MUST declare each environment variable in `src/env.ts` with a Zod schema. The server then refuses to start with a missing one. A build needs placeholder values, never the real ones | build, review |

## FQ — Tests and quality

| ID | Rule | Enforced by |
|---|---|---|
| FQ01 | MUST write tests first for server code, schemas, key factories, and helpers (Vitest `server` project) | review |
| FQ02 | SHOULD add component tests (Vitest `browser` project) for behavior risk only: permission, submit and error states, keyboard | review |
| FQ03 | MUST mock only the network boundary: a fake `fetch`. No mock of SvelteKit or Query internals | review |
| FQ04 | MUST test each `/bff/*` handler and form action without a session (401 or redirect) and without the key (403). A self-service one has no 403 test | test |
| FQ05 | MUST NOT skip, `.only`, or weaken a test or a check to get green | review |
| FQ06 | Run Playwright without asking. MUST ask before an E2E run that writes to a database without `_uat_` (`docs/testing/browser-ui.md`) | review |
| FQ07 | MUST assert the number of API calls: one per list or detail, no call per row. MUST assert the `Idempotency-Key` for S11 mutations | test |
