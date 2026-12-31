# Review — portal-auth CODE, track fe, r1

Reviewed commit: f73e756398cec894cd4e069b3bd2c9987adb45aa (base 15e2803)
Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, 11 slices, contained in an Orca worktree
Verdict: REVISE

| Slice | Content | Verdict |
|---|---|---|
| s1 | server core: hooks, session, API client, CSP | APPROVED |
| s2 | sign-in, Google start and callback | APPROVED |
| s3 | link page, registration, sign-out | REVISE |
| s4 | mail link pages, forgot page | APPROVED |
| s5 | schemas, texts, account server code | REVISE, finding rejected |
| s6 | account screen | APPROVED |
| s7 | shell, query cache, tabs | REVISE, findings rejected |
| s8 | e2e: Google, registration, helpers | REVISE |
| s9 | e2e: reset, account, a11y, config | APPROVED |
| s10 | tests of routes and helpers | APPROVED |
| s11 | small components, config, packages | REVISE |

## Findings

- s3-F1, medium, FS01 FQ04, `apps/portal-web/src/routes/logout/+page.server.ts:10`: the sign-out calls the API without a session check, and no test covers it.
  **Accepted.** No access opens, because the API answers 401. The rule still asks for the check and its test.
- s3-F2, medium, S11 FS10, the same line: no `Idempotency-Key`.
  **Rejected.** S11 covers money, quota, financial documents, and external effects. A repeated sign-out changes nothing and writes no second audit row
  (`logout` in the Portal service). `api.md` now names the reach of S11.
- s5-F1, medium, FS10 S11 T08, `apps/portal-web/src/routes/(app)/account/+page.server.ts:39`: the password change has no `Idempotency-Key`.
  **Rejected.** The same reach of S11. A replay fails on the old password with 422 `wrong_password`.
- s7-F1, medium, FA07, `apps/portal-web/src/lib/query/client.ts:36`: a module `WeakMap` holds the account id.
  **Rejected.** The key is the `QueryClient` of one request, so no request can read the entry of another one, and the entry goes with its client.
  `verify-greps` 6o passes, and `apps/admin-web` has the same reviewed code.
- s7-F2, medium, API4, `apps/portal-web/src/routes/bff/preferences/+server.ts:18`: no body limit.
  **Rejected.** adapter-node caps every body at 512 KB (`BODY_SIZE_LIMIT`, `docs/conventions/operations.md:73`).
- s8-F1, medium, `apps/portal-web/e2e/google.spec.ts:109`: cases that share a fixed Google address count the mails of earlier cases.
  **Accepted.** The count starts right before the registration of the case.
- s11-F1, medium, DS-O05, `apps/portal-web/src/lib/leave.ts:12`: every navigation to `/login` drops a draft without a question.
  **Accepted.** No link leads there, but Back does after a sign-in that opened `/account` directly. Only a session end passes. `apps/admin-web` has the
  same code: a follow-up.

Coverage: each hand-written file of the diff is in one slice. `bun.lock` is generated.
Limitations: the reviewers ran no test. The e2e cases have not run yet.
