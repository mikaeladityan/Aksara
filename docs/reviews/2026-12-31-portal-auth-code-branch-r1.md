# Review — portal-auth CODE, whole branch, r1

Reviewed commit: e70c3943c06b819f888aa66ccc986a359f7cf3fc
Reviewer: Codex CLI 0.180.0, `gpt-6-luna`, effort high, 3 slices, contained in an Orca worktree
Verdict: REVISE

The merge changed no code: the backend equals the approved a85cdb3, and the frontend equals the track. So the slices hold what no round had read.

| Slice | Content | Verdict |
|---|---|---|
| w1 | frontend fixes after the exploratory run, cb7fe00 to 29ff48d | APPROVED |
| w2 | module docs and shared product docs against the code | REVISE |
| w3 | lessons, agent rules, entry docs, plan | APPROVED |

- w2-F1, medium, `docs/modules/portal-auth/README.md:54`: the SMTP provider gets the name of a person. The code sends the address only, and
  `privacy.md` says so.
  **Accepted.** Both rows of the table say it now.
- w1-F1, low, FU08, `apps/portal-web/src/routes/login/google/callback/+server.ts:18`: a forged `state` also reads "Waktu habis".
  **Rejected.** An ended or used flow is the case of a real person, and to start again is the right step in each case.
- w3-F1, low, `README.md:7`: the state paragraph is old. **Accepted**, fixed in db43a80.
- w3-F2, low, L008 and L009 name the wrong owner of their rule. **Accepted**, fixed in db43a80.

Limitations: the reviewers ran no test.
