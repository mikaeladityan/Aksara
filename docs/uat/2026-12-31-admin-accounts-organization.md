# UAT: Accounts and the internal organization

Date: 2026-12-31 · Branches: `feature/admin-accounts-screens-fe`, `feature/admin-org-be` · Plans: [accounts](../plans/2026-12-30-admin-accounts-screens.md),
[organization](../plans/2026-12-30-admin-org-structure.md)
Result: passed · Sign-off: UAT ok, 2026-12-31

## Environment

- Databases: `aksara_dev_uat_admin_org` for 7a, `aksara_dev_uat_live_qa` for 7b and the owner (`bun scripts/uat.ts guard` → ok) · Redis index 10 and 11
- API 3100 and 3101, no worker, web app: admin-web 5185 and 5184
- Browser: Playwright 1.66.1 Chromium for 7a, the Orca browser for 7b · Viewport: 1280x800, light and dark
- Tablet and phone: left to the FE team of the owner (2026-12-30). The `phone` project stays in the Playwright config

## 7a — scripted cases

`apps/admin-web/e2e/`, 68 cases: the sign-in (admin-auth), the Accounts (admin-accounts), the organization (admin-organization AC1, AC2, AC4 to AC14), and the axe check of every screen in both
themes. AC3 of the organization is a race test of the API.

## 7b — exploratory run (Live QA)

A Claude Haiku worker without the diff, the plan, or the notes of the builders ran 15 cases as four personas. 14 pass. Case 15 (keyboard) was blocked in part, because the tool does not show the focus; the
coordinator checked the order of Tab and the return of the focus by script. The chart counts after a move, which the worker did not read, were checked the same way.

| Finding | Severity | Disposition |
|---|---|---|
| X1: "Muat ulang" asks "Buang perubahan?" first | medium | rejected: OR11, a draft is never dropped without a question |
| X2: "Buang" after a copy did not close the dialog the first time | medium | not reproduced: 3 of 3 script runs close the dialog with one press |
| X3: "Tampilkan lagi" needs a reason | low | rejected: OR3; the field has the required mark, and its error names the length |
| X4: the fold buttons are off during a search | low | accepted as it is: a search opens every level that it keeps |

## Runs

| Run | Commit | Cases | Passed | Failed | Reason |
|---|---|---|---|---|---|
| 1 | `91d8221` | 65 | 64 | 1 | a real defect: a sheet stayed on its skeleton (fixed in `8cab83f`, L007) |
| 2 | `8cab83f` | 65 | 64 | 1 | one sign-in answered 503: Redis passed its 500 ms limit on a machine with a load of 70; six repeats passed |
| 3 | `b55cfa2` | 67 | 67 | 0 | – |
| 4 | `2f89977` | 68 | 68 | 0 | – |

## Evidence check

- No picture or video is committed: they stay below `.uat/`. The approved pictures are in `docs/design/`.
- No password, code, or token is in this report.
