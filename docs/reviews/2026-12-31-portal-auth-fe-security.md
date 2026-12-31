## Frontend Security Review — portal-auth, track fe

Target: branch `feature/portal-auth-fe`, `git diff 15e2803..257cf8e` over `apps/portal-web`, `apps/admin-web`, `packages`, `scripts`,
`.github`, and `bun.lock`. Module docs: `docs/modules/portal-auth/` of `feature/portal-auth`. Reviewer: the fe worker (claude:sonnet).
This is the security gate of the building track, not the cross-model code review.

Entry points reviewed: 14. The Portal has no permission keys: each protected one checks the session.

| Route | Methods | Session check |
|---|---|---|
| `/login`, `/register`, `/forgot-password` | load, default action | public |
| `/login/google` | load, default action | public |
| `/login/google/callback` | GET | public; needs the flow cookie and `state` |
| `/login/link` | load, default action | public; needs the link cookie |
| `/register/confirm`, `/reset-password` | load, default action | public; needs the mail token |
| `(app)` layout | load | actor, UX only |
| `/account` | load; `password`, `endSession` | `requireActor` in both actions |
| `/bff/sessions` | GET | `requireActor` in the feature function |
| `/bff/preferences` | POST | `requireActor` |
| `/logout` | load, default action | none needed: it ends the own session |
| `/health` | GET | public, calls nothing |

### Must fix

**1. `apps/portal-web/src/hooks.server.ts:44-47` — the Google button answers 403 after a mail page (FS07, AC14, AC17)**

- Severity: High. It breaks a sign-in path. It opens no access.
- Scenario: a person opens the link of a mail (`/register/confirm` or `/reset-password`) and saves the password. The action redirects, and
  SvelteKit follows the redirect in the client. The document is still the one that arrived with `Referrer-Policy: no-referrer`. On `/login`
  the person presses "Lanjutkan dengan Google". This is a native form post (`google-button.svelte:11`), so Chromium sends `Origin: null`.
  The origin check of SvelteKit refuses it with 403. The same happens on `/register` after "Daftar lagi" (`dead-link.svelte:10`), and after
  a later sign-out in the same document.
- Evidence: a scratch page in headless Chromium (`/tmp/portal-auth/sec/origin.mjs`, output in `/tmp/portal-auth/sec-origin.log`). A native post
  after `history.pushState` in a `no-referrer` document sends `origin=null`. The same post from a `same-origin` document sends the origin.
  A `fetch` post from the `no-referrer` document sends the origin, so the enhanced forms work. [Certain] for the browser behaviour.
  [Likely] for the built app: this review did not run it. No test covers the path: each e2e case opens the next page with a full load.
- Fix: leave the token document with a full page load. On the two mail pages, use `location.assign` for the redirect result of the form.
  Put `data-sveltekit-reload` on their links, the dead-link button included. Keep `no-referrer`.
  Test first: an e2e case that presses the Google button on `/login` directly after a confirmation, with no `goto` between.

Disposition: accepted, with another fix (`badf548`). The two mail pages send `Referrer-Policy: strict-origin`, not `no-referrer`. The path and
the token still never leave the page, and a form post keeps its `Origin`. The submit button no longer waits for the script, and the `noscript`
line is gone. Chromium proof with the built app and a fake API (`/tmp/portal-auth/fe/origin-proof.mjs`): before the change, a native post and the
Google button after a save sent `Origin: null` and got 403 on both pages. After it, both send the origin and get 303, and no referrer holds the
mail path or the token. An e2e case in `google.spec.ts` presses the Google button right after a confirmation; it has not run against a stack.
`docs/modules/portal-auth/ui.md` still says `no-referrer`: T15 updates it.

### Should fix

**2. `apps/portal-web/src/routes/login/+page.server.ts:46` and `routes/logout/+page.server.ts:12` — the link cookie survives (FS02)**

- Severity: Medium.
- Scenario: on a shared school computer, person A reaches `/login/link`, goes back, and signs in with the password. A then signs out.
  `__Host-portal-link` lives up to 10 minutes. Person B opens `/login/link` and reads the email of A (`link/+page.server.ts:19`).
  B cannot link or sign in without the password of A.
- Fix: call `clearGoogleLink` in the password sign-in and in sign-out. Test first: both actions delete the cookie.

Disposition: accepted (`421196c`). The password sign-in and the sign-out clear `__Host-portal-link` and `__Host-portal-google`.

**3. `apps/portal-web/src/lib/query/client.ts:42` — no test shows that a second account loses the data of the first (FD05)**

- Severity: Low. The code is right: `(app)/+layout.ts` and `login/+page.ts` call `useAccount`. No test fails when a call goes away.
- Scenario: a later change drops the call. The next person in the same tab sees the session list of the last one for up to 30 s.
- Fix: add the test that the security checklist names (two accounts in one tab).

Disposition: accepted (`75045c4`). `src/routes/two-accounts.test.ts` runs two accounts in one tab. It fails without either `useAccount` call.

### Nit

**4. `apps/portal-web/src/routes/bff/preferences/+server.ts:12` — no `Origin` check on a JSON mutation (FS07)**

- Scenario: the checklist asks for the check, because SvelteKit does not cover JSON. A cross-site page cannot use this gap today: the cookie
  is `SameSite=Lax`, and a JSON post from another origin needs a preflight that gets no CORS headers. The effect is a theme or a sidebar.
  `apps/admin-web` has the same code.
- Fix: refuse a request whose `Origin` is not `event.url.origin`, in both apps, or record the exception in the rule.

Disposition: accepted for the Portal only (`2e8943c`). `/bff/preferences` refuses a foreign, `null`, or missing `Origin` with 403.
`apps/admin-web` stays as it is.

**5. `apps/portal-web/src/env.ts:9` and `vite.config.ts:13` — `GOOGLE_ORIGIN` can differ between build and run (FS08)**

- Scenario: the build reads one value into the CSP, and the server reads another one. The browser then blocks the redirect to Google, and
  the server logs nothing. A build made for UAT and then deployed allows the fake origin in `form-action`. The schema also takes `http:`.
  It fails closed or needs an operator error.
- Fix: in T15, name `GOOGLE_ORIGIN` as a build and run value in `docs/conventions/operations.md`, and say that a release build leaves it
  unset. Name the Portal values of `ORIGIN`, `ADDRESS_HEADER`, and `XFF_DEPTH` there too.

Disposition: accepted as a text. The orchestrator writes it in T15. No code.

**6. `apps/portal-web/src/routes/login/google/+page.server.ts:32` — the return page has no length limit (FS04)**

- Scenario: a crafted `/login?redirect=/aaa…` of several kilobytes makes the flow cookie larger than a browser keeps. The Google sign-in then
  ends with `google_failed`. Nothing leaks.
- Fix: in `redirectTarget`, fall back to `/` above a fixed length, such as 500 characters.

Disposition: accepted (`08bbe3a`). `redirectTarget` falls back to `/` when the safe target is longer than 500 characters.

### Coverage (by exception)

- FS09 and FS10: no money, quota, score, or exam mutation. The API guards of the mail routes are the S11 exceptions of the module README.
- FD10: the only mutations of a session call `refresh`. FD11, FD12, uploads, exports, SSE, and rich text do not apply.
- FU10 and FQ06: the T14 cases exist, but they never ran. No axe result and no e2e result exists yet.

### Checked, no issue

- Each form action and `/bff/*` handler with own data checks the session before other work. The two action inputs without Superforms are
  parsed with Zod (`z.uuid()` for the session id).
- Google cookies: both are `__Host-`, httpOnly, Secure, Lax, 10 minutes. A changed flow token or `state` goes to the API, which decides.
  A changed return page passes `safeRedirect` again. A changed link cookie changes only the own screen; Svelte escapes the email.
- The callback takes the flow cookie before the API call. It is the one `GET` that makes a session, and it needs the cookie of this browser.
  The browser goes to Google only when the address has the allowed origin.
- Return page: every redirect with a target passes `safeRedirect`, on the sign-in, registration, Google, link, and `(app)` paths.
- Mail token: not in logs (the log names the route pattern), titles, page data, or an action result. Both mail pages send `no-referrer`.
  Their load only reads.
- Data to the browser: the layout sends id, name, and email. The session list sends id, current, device, IP, and time. No token, challenge,
  raw user agent, or raw API answer. No password goes back from an action.
- Query cache: one client per request on the server. Sign-out, session end, and account change clear it, and the other tabs reload.
- CSP: nonce mode, `default-src 'none'`, no `unsafe-eval`, `frame-ancestors 'none'`, `base-uri 'none'`. `unsafe-inline` only for style
  attributes. `no-store` on every answer of the hook. `z.config({ jitless: true })` is set.
- Texts: sign-in shows one text for 401 and 422. Registration and reset show one text for every email. `google_confirm` names no account.
- e2e database helper: only a local `_uat_` database without a query part, fixed statements, values quoted by psql, a clean environment,
  and errors without values. `.uat/` is in `.gitignore`.
- FS04, FU02, DS-C02: the Google colors are tokens in `styles.css`. `verify-greps` 6a–6p: no hit.
- `apps/admin-web`, `packages/web-core`, CI, and `scripts`: a move of `deviceName`, one path filter, one test value. No behaviour change.
- `bun audit`: no vulnerability in 371 packages.

### Dispositions

Written under each finding. Fixed on 2026-12-31 by the fe worker (claude:sonnet). The cross-model code review is still to do.
