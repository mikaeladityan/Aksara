# Review — portal-auth CODE, track be, r1

Reviewed commit: 96b2d6794966d5491432e145fff4646f0cb8e91e (base e9c38ca)
Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, 15 slices, contained in an Orca worktree
Verdict: REVISE

| Slice | Content | Verdict |
|---|---|---|
| b1 | migration, grants, schema tests | APPROVED |
| b2 | mailer, outbox, token audiences | APPROVED |
| b3 | code exchange, claim checks | APPROVED |
| b4 | settings, wiring, middleware, dependencies | APPROVED |
| b5 | sign-in, sessions, own password | REVISE |
| b6 | Google flow | APPROVED |
| b7 | registration and reset links | APPROVED |
| b8 | SQL, purge, link handlers | APPROVED |
| b9 | handlers, DTOs, errors | APPROVED |
| b10 | mail jobs, claim, dispatcher | REVISE |
| b11 | job tests, schedules | APPROVED |
| b12 | HTTP tests of the links | REVISE |
| b13 | HTTP tests of Google | APPROVED |
| b14 | HTTP tests of the session, search for secrets | REVISE |
| b15 | fake Google | APPROVED |

## Findings

- b5-F1, medium, S02, `apps/core-api/src/modules/portal/auth/service.rs:431`: a sign-in above 10 sessions ends the oldest one without a trace.
  **Accepted, with a smaller fix.** The row `portal_auth.login` names the ids of the ended sessions. One row, no write in a loop (D09).
- b10-F1, medium, J05, `apps/core-api/src/modules/portal/auth/jobs.rs:223`: a refused mail goes back through the outbox, while `flow.md` names the
  retry of the platform.
  **Accepted as a conflict of the docs.** The code follows the security finding F2 of this track. `flow.md` and the SOP table of the README now
  state the pauses and the exception to J05.
- b12-F1, medium, S15, `apps/core-api/tests/it/portal_links.rs:267`: the tests of a known and an unknown email compare the status only.
  **Accepted.** They compare the bodies too.
- b14-F1, medium, S03 T11, `apps/core-api/tests/it/portal_secrets.rs:253`: AB9 also names the logs, and no test reads them for the HTTP flows.
  **Accepted.**
- b15-F1, low, S22, `apps/core-api/src/bin/uat_google.rs:183`: the map of the codes has no cap.
  **Accepted risk.** The program lives for one local UAT run, listens on 127.0.0.1, and never ships.
- Orchestrator, low, T07: the test of parallel Google links uses 5 calls. It gets 10.

Coverage: each hand-written file of the diff is in one slice. `.sqlx`, `openapi.json`, and `Cargo.lock` are generated.
Limitations: the reviewers ran no test.
