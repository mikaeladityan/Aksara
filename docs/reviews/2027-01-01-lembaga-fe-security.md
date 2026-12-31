## Frontend Security Review — lembaga, track fe

Target: branch `feature/lembaga-fe`, `git diff 6dc19af..60e94b9` over `apps/portal-web` and `packages`. Module docs:
`docs/modules/lembaga/`. Reviewer: a fe security worker (claude:sonnet). This is the security gate of the track, not the
cross-model code review. No finding is fixed here.

Result: no Must fix. 3 Low, 3 Nit.

Entry points reviewed: 23. A route with a key names it. The API checks every key again.

| Route | Methods | Session and key |
|---|---|---|
| `/` | `create`, `reopen` | `requireOperation` before the parse |
| `/lembaga` | `edit`, `close`, `leave` | `requireActor` first; `requireTenantCall` in the feature function |
| `/lembaga/members` | `invite`, `roles`, `remove`, `resend`, `withdraw` | `requireActor` first; `requireTenantCall` with `members:write` in the feature function |
| `/invitations/[id]` | `accept`, `decline` | `requireOperation` in the feature function, before the id parse |
| `/bff/active-tenant` | PUT | `requireOperation`, then the `Origin` check, then Zod |
| `/bff/tenants`, `/bff/invitations`, `/bff/invitations/[id]`, `/bff/regions` | GET | `requireOperation` in the feature function |
| `/bff/tenant`, `/bff/tenant/members`, `/bff/tenant/invitations` | GET | `requireTenantCall`; `members:read` for the two lists |
| `/login`, `/login/link`, `/login/google/callback` | action, GET | public; changed for the sign-in target only |
| `(app)` layout, `/`, `/lembaga`, `/lembaga/members` | load | UX only |

The probes P1 to P4 ran in the Vitest `server` project on 2027-01-01. The probe file was removed afterwards.

### Must fix

None.

### Should fix

**1. `apps/portal-web/src/lib/features/tenants/queries.ts:75` — the invitation id of the address goes into the path (FF05)**

- Severity: Low. It reads with the own session only. No data of another account and no write is reachable.
- Scenario: a person opens a crafted link `/invitations/..%2Ftenant%3Ftenant%3Dx%23`. SvelteKit decodes the parameter. The load of
  `invitations/[id]/+page.ts:8` then reads `/bff/tenant?tenant=x#?` in place of an invitation. Every GET of the app is reachable in this way.
  The answer has no field `invitation`, so the page shows the skeleton with no end. The answer stays in the query cache under the invitation key.
  The `z.uuid()` check of `getInvitation` never runs, because the request does not reach that handler.
- Evidence: probe P1 asked for `http://app.test/bff/tenant?tenant=x#?`. [Certain] for the path. [Likely] for the decoding: read in
  `@sveltejs/kit/src/utils/routing.js:254`, not run in the app.
- Fix: in `+page.ts`, parse `params.id` with `z.uuid()`. An id that fails shows "Undangan ini sudah tidak berlaku." without a request.
  Test first.

**2. `apps/portal-web/src/lib/query/tabs.ts:30-31` — a tab that keeps its draft stops to listen (FD05, FD10)**

- Severity: Low. The API still refuses a write of the old tab (AB12). Data stays on screen.
- Scenario: tab 1 has a draft on `/lembaga/members`. Tab 2 switches the Lembaga. Tab 1 closes its channel and calls `location.reload()`.
  The browser asks, and the person stays. Later the person signs out in tab 2. Tab 1 hears nothing. It still shows the names and the emails of
  the members until its next request. The channel close is older than this range. The range adds the reload at each tenant change, so the path
  is now common.
- Evidence: probe P4. After one `reload` message and a sign-out message, `reload` ran once. [Certain] for the deaf channel. [Likely] for the
  browser question: the draft guard cancels an unload; this review did not run it.
- Fix: keep the channel open after a tenant message. At a message of another account or of a sign-out, call `client.clear()` before the reload.
  Test first in `tabs.test.ts`.

**3. `apps/portal-web/src/routes/(app)/lembaga/+page.server.ts:31-45` and `members/+page.server.ts:61-90` — the key is checked after the form (FS01, FF05)**

- Severity: Low. No API call and no effect happens without the key.
- Scenario: a member without `members:write` posts `?/invite` with a bad body. The answer is 422 with the field errors, not 403. The same holds
  for `roles` and `remove`. `edit` and `close` have the same order with their keys.
- Evidence: probe P2. Invalid body: 422. Valid body: 403. No API request in either case.
- Fix: call `requireTenantCall` with `form.data.tenant_id` before the `form.valid` branch, inside the `try`. It keeps the text of
  `tenant_changed`. Test first: the invalid body without the key gives 403.

### Nit

**4. `apps/portal-web/src/lib/features/tenants/components/sent-invitation-table.svelte:41` — the resend key dies with the table (FS09)**

- Scenario: the answer of "Kirim ulang" gets lost. The person opens the tab "Anggota" and comes back. The table is new, so the next click sends
  a new `Idempotency-Key`. A second mail can leave. The API slot bounds it (60 seconds, 3 an hour, AB13).
- Fix: keep the key map in `members/+page.svelte`, or record the exception in `ui.md`.

**5. `apps/portal-web/src/lib/features/tenants/schema.ts:11,69` and `routes/bff/regions/+server.ts:6` — inputs without a maximum (FF05)**

- Scenario: a crafted post holds 20,000 roles or a `tenant_id` of 100,000 characters. The schema of `inviteMemberForm` takes it (probe P3).
  `/bff/regions` sends `q` on without a parse. The API refuses a repeated role, a bad UUID, and a `q` above 100 characters. The body limit of
  the server bounds the size. Only the own request gets slower.
- Fix: `.max(ROLES.length)` on `roles`, `.max(36)` on `tenant_id`, and a maximum of 100 on `q`.

**6. `apps/core-api/src/modules/portal/tenants/dto.rs:79-91` — a name takes invisible direction marks (H02)**

- Scenario: the Pemilik of a Lembaga puts U+202E or zero-width characters into its name. `is_control` covers the category Cc only. An invited
  person and a member then read another order of letters on the invitation page, in the switcher, and in the dialog titles. The text stays text:
  no script runs. The invitation page warns "Belum diperiksa Tim Aksara".
- Fix: in the API, refuse the direction marks U+202A–U+202E and U+2066–U+2069 in a name. This is work of track be.
- Also, not verified in a browser: `ObjectHeader` (`packages/ui/src/components/object-header/object-header.svelte:29`) and the dialog titles
  set no `wrap-anywhere`. A name of 100 characters without a space can widen the page. [Guessing] Check it in the UAT run.

### Coverage (by exception)

- FD11 and FU10: not a security check. No axe result and no e2e result exists for these screens (T13).
- FS10: no money, score, or exam mutation. Uploads, exports, SSE, and rich text do not apply.
- Not run: the built app, a browser, and the real API. The API side was read for BR5, the `X-Expected-Tenant` gate, and the input limits only.

### Checked, no issue

- AB12: the edit, close, leave, invite, roles, remove, and withdraw forms keep the Lembaga of the moment they were made. The resend form takes
  the Lembaga of the page. No call to `/portal/tenant*` takes it from the session: `requireTenantCall` sends the value of the page as
  `X-Expected-Tenant`, and `access.rs:31-40` of the API refuses another one. A missing or bad value gives `tenant_changed` without a call.
  A keyed operation of another active Lembaga gives the same, before the key check.
- Query cache: each key of tenant data holds the Lembaga. A switch, a leave, a close, a create, an accept, and a reopen clear the cache and
  reload the other tabs (but see finding 2). Sign-out and account change did not change. `keepPreviousData` stays inside one Lembaga: a tenant
  change leaves the page. History state holds `back` only. Superforms data holds the own input only. No toast names another Lembaga.
- Unknown, huge, and repeated query fields: the list routes drop an unknown field, and a bad `role` or `cursor` falls back. A repeated field
  takes the last value. The parse of `memberSearch` runs before the session check, but it cannot throw and has no effect.
- Data to the browser: each load and `/bff/*` answer names its fields. `/bff/regions` passes the option items of the API (`id`, `label`,
  `hint`). No token, `event.locals`, or raw profile. The layout sends id and name of the open Lembaga and the keys of the active one.
- Names and emails: no `{@html}`. Svelte escapes text and `aria-label`. No page title holds a name. Lists and tables wrap a long value.
- URL and logs: the URL holds ids, `tab`, `role`, a date cursor, and a city search. No name and no email (FS11). The log names the route pattern.
- "high": `members/+page.server.ts:37` reads the own role `owner`. It is UX only. The API refuses with `members:admin` in `require_reach` for
  invite, resend, withdraw, roles, and removal.
- Sign-in: `signInTarget` keeps the safe target of `redirectTarget`, else takes `TENANT_HOME` or `/`. It adds no open redirect. The invitation
  link survives the sign-in (`login.test.ts`). A failed call falls back to `/`.
- `Idempotency-Key`: create and invite take one per form instance and keep it after a lost answer. Resend keeps one per row (finding 4).
- Errors: an unknown code shows "Permintaan ditolak.", a 5xx shows the generic text. No message of the API reaches the page (FS06).
- `/bff/active-tenant`: session, `Origin` equality, and `z.uuid()` (FS07).
- `packages`: a date format, two text props, and a minimum and a note of `ReasonDialog`. All render as text.
- `verify-greps` 6a–6p: no hit. `bun audit`: no vulnerability in 371 packages.

### Dispositions

By the orchestrator on 2027-01-01. Every finding is accepted and fixed. Review: `2027-01-01-lembaga-code-fe-r2.md`.

| Finding | Commit | Result |
|---|---|---|
| 1 | `ecebd47` | An id that is no UUID sends no request and shows "Undangan ini sudah tidak berlaku." |
| 2 | `ecebd47` | The channel stays open. A sign-out or another account clears the query data before the reload. The name in the topbar stays until the reload |
| 3 | `ecebd47` | The session and the key come before the 422 of each form |
| 4 | `ecebd47` | The page holds the resend keys |
| 5 | `ecebd47` | `roles` has at most 5 values, `tenant_id` 36 characters. A `q` above 100 characters gives an empty list |
| 6 | `3187bf2` | The API refuses direction marks in the name of a Lembaga. T13 checks the long name |
