# UAT: admin-web gaps

Date: 2026-12-31 · Branch: `bugfix/admin-web-gaps` · Plan: [2026-12-31-admin-web-gaps](../plans/2026-12-31-admin-web-gaps.md)
Result: passed · Sign-off: UAT ok, 2026-12-31

## Environment

- Database: `aksara_dev_uat_admin_web_gaps` (`bun scripts/uat.ts guard` → ok) · Redis index 11
- API 3102 and worker, built from `bugfix/admin-session-revoke` (`cae0880`) · admin-web 5194 · portal-web 5197 · Mailpit
- Browser: Playwright 1.61 Chromium, headless; Orca browser for 7b · Viewport: 1280x800
- Fixture accounts: `uat-admin@example.test` and synthetic `uat-*@example.test`

## 7a — scripted cases

The cases of this change. The whole desktop suite of the Admin app also ran (Runs). The videos stay in `.uat/admin-web-gaps/`.

| AC | Test | Result | Screenshot |
|---|---|---|---|
| AC16 | Back to the sign-in asks, and "Buang" drops the draft | passed | [question](2026-12-31-admin-web-gaps/ac16-confirm.png) |
| AC16 | one Back to the code step asks, and "Buang" drops the draft | passed | [after "Buang"](2026-12-31-admin-web-gaps/ac16-after-buang.png) |
| AC16 | Back to the sign-in without a target leads home after "Buang" | passed | – |
| AC17 | an unknown page shows Indonesian text only | passed | [page](2026-12-31-admin-web-gaps/ac17-signedin-404.png) |
| AC6 organization | a sign-out with a draft order asks nothing | passed | [after "Keluar"](2026-12-31-admin-web-gaps/ac6-after-keluar.png) |
| AC21 Portal | Back to the sign-in asks, and "Buang" drops the password draft | passed | [new sheet](2026-12-31-admin-web-gaps/portal-after-buang.png) |

RED evidence: AC16 (first form) and AC17 failed on the build of `db43a80`. The three AC16 cases failed on the build of `3e29c0f`.

## 7b — exploratory run

Agent: claude:sonnet, new session, prompt `.agents/prompt-uat-explore.md`, no diff given. Build: `3e29c0f`.

| AC | Seen | Result |
|---|---|---|
| AC16 | The question shows, Escape and "Batal" keep the text. "Buang" does not leave the page | fail → X3 |
| AC6 organization | A menu link, another tab, and Back ask. "Keluar" shows the sign-in at once | pass |
| AC17, signed in and signed out | Indonesian text only. "Ke beranda", a reload, Back, and Forward work | pass |
| Theme and sidebar | Both stay after a reload | pass |

Findings:

- X1 (withdrawn): the sign-in answered an error → the test server expected a proxy header that this browser does not send. Not a defect of the app.
- X2 (low): the error page of an unknown address offers "Coba lagi" as the first action → accepted by the owner: fixed in `ecf22db`.
- X3 (high): after "Buang" on Back to the sign-in, the sheet and the draft stay ([picture](2026-12-31-admin-web-gaps/x3-buang-stuck.png)) → accepted: fixed
  in `cfe4904` and `35c3a4d`, both apps.
- X4 (medium): the text "Data ini diubah oleh admin lain." on `/account` reads like a warning. It is older than this branch → accepted by the owner: fixed in `ecf22db`.
- Older than this branch, not fixed: Back after a sign-out, or without a draft, can show the right page under a wrong address. No data shows.

Not tried by hand: the end of a session with a draft (unit test only), the Back button of the browser itself, phone and tablet.

## Runs

| Run | Commit | Cases | Passed | Failed |
|---|---|---|---|---|
| 1 | `3e29c0f` | Admin desktop suite | 71 | 0 |
| 2 | `35c3a4d` | Admin desktop suite | 72 | 1 |
| 3 | `35c3a4d` | Portal `account.spec.ts` | 3 | 0 |
| 4 | `35c3a4d` | the failed case and the cases of this change | 6 | 0 |
| 5 | `ecf22db` | Admin `sign-in.spec.ts` and `a11y.spec.ts` | 27 | 0 |

The failed case of run 2 (AC6 no session) met a deadlock of the database during a change of a temporary password. The Postgres log shows it at
19:35:14: `admin_super_admin_guard()` waits at COMMIT for its advisory lock, and a parallel request that holds this lock waits for a row of
the first one. The branch does not touch that code. It is a separate bug of the API.

## Evidence check

- [x] Each PNG was checked: no password, token, cookie, or reset link is visible.
- [x] No video, trace, HTML report, or JSON file was committed or uploaded.
