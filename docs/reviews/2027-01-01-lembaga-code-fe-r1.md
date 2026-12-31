# Review — lembaga CODE, track fe, r1

Reviewed commit: 60e94b9 (base 6dc19af, over `apps/portal-web` and `packages`)
Reviewer: Codex CLI, `gpt-6-luna`, effort high, 12 slices, contained in an Orca worktree
Verdict: REVISE

| Slice | Content | Verdict |
|---|---|---|
| f1 | session, guard of the active Lembaga, sign-in target | APPROVED |
| f2 | shell, switcher, tab sync | REVISE, findings rejected |
| f3 | server functions, query keys, schemas, error mapping | REVISE, finding rejected |
| f4 | BFF handlers and test helpers | REVISE, finding rejected |
| f5 | home, create, reopen | APPROVED |
| f6 | invitation page, `packages` | APPROVED |
| f7 | profile: edit, close, leave | APPROVED |
| f8 | tests of the profile | APPROVED |
| f9 | members page, tables, server functions | REVISE |
| f10 | forms and dialogs of the members page | APPROVED |
| f11 | tests of the actions of the members page | REVISE |
| f12 | browser tests of the forms | APPROVED |

## Findings

- f2-F1, medium, DS-M03 FD11, `apps/portal-web/src/lib/query/tabs.ts:28`: a switch in another tab reloads a page with a draft.
  **Rejected.** Every form sheet mounts `DraftGuard`. `leaveStep` answers `browser` for an unload, so `beforeNavigate` cancels and the browser asks. In the same tab a sheet is modal, so
  the switcher is out of reach. T13 runs the case in a real browser.
- f2-F2, medium, FD05, `apps/portal-web/src/lib/components/shell/switch-tenant.ts:13`: a lost answer of a switch keeps the cache.
  **Rejected.** The cache holds the Lembaga that the page still names, and the person may read it. Every later call sends that Lembaga, so the API answers 409 `tenant_changed` with "Muat
  ulang". The PUT can run again without harm.
- f3-F1, medium, FD03, `apps/portal-web/src/lib/features/tenants/action-failure.ts:22`: a 404 of an action is not `error(404)`.
  **Rejected.** `ui.md` → Messages gives `not_a_member` (404) a text and the home page, and FF06 shows an action error in its dialog. The loads follow FD03.
- f4-F1, medium, FS11, `apps/portal-web/src/routes/bff/regions/+server.ts:5`: the city search is in the URL.
  **Rejected.** FS11 names a search text that can hold a name or an email. This field asks for a city, and `GET /portal/regions/options` is the approved contract.
- f9-F1, medium, FD10, `apps/portal-web/src/routes/(app)/lembaga/members/+page.svelte:109`: a change of the own roles does not reach the other tabs. **Accepted.**
- f11-F1, medium, FS01, `apps/portal-web/src/routes/(app)/lembaga/members/members.test.ts:170`: no test of 401 and 403 for the roles, and none of 401 for the removal.
  **Accepted.** The part "an Admin Lembaga sends a high role and no call leaves" changes: the API decides BR5, so the test proves the error at the field.
- f8-F1, low, L013: the tests of "Batal" do not assert that the dialog is gone. **Accepted.**
- f12-F1, low, AB12: the retry test checks the key only. **Accepted.**

Coverage: every changed file of `apps/portal-web` and `packages` is in one slice.
Limitations: the reviewers ran no test. The e2e cases have not run yet.
