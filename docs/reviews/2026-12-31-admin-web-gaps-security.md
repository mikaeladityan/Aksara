# Frontend Security Review — admin-web gaps (T1–T3)

Date: 2026-12-31 · Diff: `1e53867..HEAD` on `bugfix/admin-web-gaps` · Reviewer: the building session

Entry points reviewed: 1 handler (`POST /bff/preferences` → session only, a self-service call).
Also reviewed: `handleError` in both Admin hooks, `+error.svelte`, `leaveStep` and `guardDraft` in both web apps,
and the Portal imports of `frameworkText` and `NOT_FOUND`.

## 🔴 Must fix

None.

## 🟡 Should fix

None.

## Observation (not a finding, outside this diff)

O1. `apps/admin-web/src/routes/bff/accounts/+server.ts:7` is a JSON `POST` without an `Origin` check.
It only reads, so FS07 does not require the check. A cross-origin JSON post needs a preflight, which the app does not allow.
Proposed fix, only if every `POST` must check: move the `Origin` check of the preferences handler into one app helper.

## Coverage (owasp.md)

- Idempotency: n/a: no S11 mutation. The preferences post writes the same cookies on a repeat.
- Race conditions: n/a: no shared state on the server.
- N+1: n/a: no new API call.
- Checked, not found: A01–A10, API1–API10

## ✅ Checked, no issue

- FS01: `POST /bff/preferences` checks the session before the `Origin` and the body.
- FS07: a foreign, `null`, or missing `Origin` gets 403 and writes no cookie (tests in `preferences.test.ts`).
  The browser caller is a same-origin `fetch`, which sends `Origin`. The SvelteKit origin check stays on.
  The check compares with `event.url.origin`, as in the Portal. A proxy must keep the public origin.
- FS06, FS11: an error of the framework shows a fixed Indonesian text. No upstream text reaches the page.
  The `ApiError`, `ZodError`, and unknown branches of `handleError` are unchanged.
- FD02: the hooks return a fixed message and the request id only.
- DS-O05: a session end and a sign-out use a navigation of the app, so no question holds the page open.
  Back and Forward to `/login` ask first. The draft stays in memory only.
- Packages: no dependency changed, so `bun audit` did not run.
