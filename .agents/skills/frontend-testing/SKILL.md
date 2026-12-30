---
name: frontend-testing
description: 'Write, fix, and run frontend tests: Vitest server project (BFF handlers, actions, schemas, keys), Vitest browser project (Svelte components in Chromium), Playwright for UAT. Use for any frontend logic change (test-first), a frontend bug, red or flaky tests, "tambah test", "e2e", "vitest error".'
---

# Frontend — Tests

Rules: FQ01–FQ07. Policy: `docs/conventions/testing-policy.md`.

| What | Project | File |
|---|---|---|
| Server code, schemas, keys, labels, helpers | `server` (Node) | `*.test.ts` |
| Components with behavior risk | `browser` (Chromium) | `*.browser.test.ts` |
| A complete flow on the real stack | Playwright in the UAT phase | `docs/testing/browser-ui.md` |

A working set in `../frontend-dev-flow/templates/app/package.json` and beside it: `src/**/*.test.ts` and `test/e2e.ts` (browser, mock API, axe, CSP).

A test sits next to its source. Write it first and watch it fail for the right reason.

## Commands

```bash
bun run --cwd apps/admin-web test src/lib/features/accounts                    # one feature
bun run --cwd apps/admin-web test --project server src/lib/features/accounts   # logic only
bun turbo run test --filter=!core-api --concurrency=1                          # full, only in the gate
```

Chromium is needed once per machine: `bunx playwright install chromium`. Ask first; it is a download.

## Server tests

Call the real handler with a small event: a `Request`, `locals` with an API client on a fake `fetch`,
and a cookie jar. Do not mock SvelteKit, Zod, or the query library (FQ03).

Each `/bff/*` handler and form action has these cases:

1. no session → 401, or a redirect for a page action;
2. session without the key → 403, and zero API calls;
3. success → the exact returned fields and the exact number of API calls (FQ07);
4. API 404, 409, 422, and 500 → the mapped answer, and no upstream text on a 500;
5. an S11 mutation → the `Idempotency-Key` arrives, and a retry sends the same one.

## Component tests

Use `await render(...)` of `vitest-browser-svelte` and role locators: `page.getByRole("button", { name: "Simpan" })`.
Test what the user sees: a hidden action, an error that keeps the input, focus, Escape, a double click.
No snapshot, no class assertion, no fixed wait. Presentation alone needs a browser look, not a test.

## Flaky or red

Find the cause (`bug-fix`). Do not raise a timeout, add a retry, or skip. Usual causes: a missing `await`
on an expect, state shared by a module, a real clock, or two parallel Chromium runs.
