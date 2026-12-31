# Plan: admin-web gaps found by portal-auth

Date: 2026-12-31 · Branch: `bugfix/admin-web-gaps` (flow §2.0) · Tier: Bug · Job: bugfix
Modules: [admin-auth](../modules/admin-auth/README.md)

## Brief

- Goal: Back drops a draft without a question, a JSON post checks no `Origin`, and the error page shows English text.
- Expected result: Back asks "Buang perubahan?", a foreign `Origin` gets 403, and every error page is in Indonesian.
- Non-goals: a new look of the error page. `apps/portal-web` changes only in T1 (approved by the user) and in the imports of T3.

## Design

- Draft, expected by DS-O05. Cause: `apps/admin-web/src/lib/leave.ts:12` passes every navigation to `/login`. Fix: only Back and Forward
  (`popstate`) ask there. The app itself opens `/login` only after the session is over, so a session end and a sign-out still pass.
- Both apps get this rule. The Portal rule (`reason=ended`) goes away. The order draft of the Positions tab is on the page, so a sign-out would ask after the session
  is gone. Back to `/login?reason=ended` would also still drop the draft.
- `Origin`, expected by FS07. Cause: `apps/admin-web/src/routes/bff/preferences/+server.ts:12` has no check, and SvelteKit covers forms only.
  Fix: the check of the Portal. The risk is low: the cookie is `SameSite=Lax`. `/bff/accounts` only reads.
- Error text, expected by FS06. Cause: `apps/admin-web/src/hooks.server.ts` and `hooks.client.ts` keep the text of the framework, such as
  "Not Found". Fix: `pageErrorText` (the `frameworkText` of the Portal, with a neutral name after review r1) moves to `packages/web-core/src/api-error.ts`, next to `GENERIC`, the only thing it imports
  (L011 holds). Both apps use it. For a 404 of the framework the Admin page shows a help line, not its title twice.

Coverage: C7 Clear (DS-O05), C8 Clear (FS07, reproduced), C11 N/A (no contract change), C13 Clear (T1–T3)

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Verification | Depends |
|---|---|---|---|---|---|---|
| T1 | fe | draft guard | `apps/admin-web/src/lib/leave.ts`, `apps/admin-web/src/lib/leave.test.ts`, `apps/admin-web/src/lib/draft-guard.svelte.ts`, the same 3 files in `apps/portal-web` | `frontend-route`, `frontend-testing` | `cd apps/admin-web && bunx vitest run --project server src/lib/leave.test.ts`, the same in `apps/portal-web` (the Back cases fail first) | – |
| T2 | fe | BFF | `apps/admin-web/src/routes/bff/preferences/` | `frontend-api-client`, `frontend-testing` | `cd apps/admin-web && bunx vitest run --project server src/routes/bff/preferences` (3 cases fail first) | – |
| T3 | fe | error page | `packages/web-core/src/api-error.ts`, the 3 imports of the Portal copy, which goes away, `apps/admin-web/src/hooks.server.ts`, `apps/admin-web/src/hooks.server.test.ts`, `apps/admin-web/src/hooks.client.ts`, `apps/admin-web/src/routes/+error.svelte` | `frontend-ui`, `frontend-testing` | `cd apps/admin-web && bunx vitest run --project server src/hooks.server.test.ts` (2 cases fail first); the same file and `error-view` in `apps/portal-web` stay green; picture of an unknown page | – |

## Execution Context

- Plan approved: user, 2026-12-31 (Plan stop, flow §5)
- Execution mode: 1 (after the Plan stop; flow §5)
- Session environment: Env: local-dev · Harness: orca 1.4.329 · Session: claude:opus-5.6
- Main executor: claude:sonnet
- Code reviewer: codex:gpt-6-luna high
- Review cap: 5
- Finish: stop before push

## Record

Bug: Back drops a draft, a JSON post checks no `Origin`, and the error page shows English text.
Root cause: `leave.ts` passed every navigation to `/login`. `/bff/preferences` had no check of its own. `handleError` kept the text of the
framework — evidence: `/tmp/admin-weak-points/fe-T1-red-admin.log`, `fe-T1-red-portal.log`, `fe-T2-red.log`, `fe-T3-red.log`.
Fix: `d713e5b` and `72cb29d` and, after UAT finding X3, `cfe4904` and `35c3a4d` (T1), `422a5ee` (T2), `ab87895` and `61ffa73` (T3). The UAT findings X2 and X4, approved by the owner: `ecf22db`.
Test: `leave.test.ts` in both apps — 2 cases failed in each app before, 9 pass after. `preferences.test.ts` — 3 failed before, 9 pass after.
`hooks.server.test.ts` of the Admin app — 2 failed before, 18 pass after.
Verification: `lint:web`, `turbo run check test build`, and `verify-greps` exit 0: ui 114, web-core 73, admin 784, portal 254 passed.
Security: none — checked: `docs/reviews/2026-12-31-admin-web-gaps-security.md`.
Review: `docs/reviews/2026-12-31-admin-web-gaps-code-branch-r1.md` (REVISE), `-r2.md` and `-r3.md` (APPROVED at `35c3a4d`), `-r4.md`
Related risks: `POST /bff/accounts` checks no `Origin`. It only reads, so FS07 does not ask for it.

UAT: [2026-12-31-admin-web-gaps](../uat/2026-12-31-admin-web-gaps.md)
UAT sign-off: UAT ok, 2026-12-31. The owner also accepted the commit named `fixup!` as it is.

Lessons: L013 (press both buttons of a question), L014 (the proxy header of a UAT server)
