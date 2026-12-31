# UAT: portal-auth

Date: 2026-12-31 · Branch: `feature/portal-auth` · Plan: [portal-auth](../plans/2026-12-31-portal-auth.md)
Result: passed · Sign-off: UAT ok, 2026-12-31

## Environment

- Database: `aksara_dev_uat_portal_auth` (`bun scripts/uat.ts guard` → ok) · Redis index 12
- API 3103, worker with schedules, Mailpit 1025 and 8025 (real SMTP), fake Google 3199, web app: portal-web 5185 (production build)
- Browser: Playwright Chromium 1.66.1, headless · Viewport: 1280x800. Desktop only (owner, 2026-12-30); the team tests phones later
- Fixture accounts: each case makes its own `uat-<uuid>@example.test`; the fake Google has five fixed `uat.*@example.test` identities

## 7a — scripted cases

Run 2, on the merged code. Three more cases check the accessibility of every screen with axe, in both themes: 3 of 3 passed.

| AC | Test | Result | Screenshot |
|---|---|---|---|
| AC1 | AC1 a new person registers, sets a password from the link, and signs in | passed | [png](2026-12-31-portal-auth/home.png) |
| AC2 | AC2 a link of 25 hours ago says that it ended and offers a new registration | passed | – |
| AC3 | AC3 the first of two registration links is refused and the second works | passed | [png](2026-12-31-portal-auth/registration-confirmed.png) |
| AC4 | AC4 a known email in capitals gets the same answer, no second account, and a notice mail | passed | – |
| AC6 | AC6 a session without activity for 12 hours shows that it ended | passed | [png](2026-12-31-portal-auth/session-ended.png) |
| AC9 | AC9 a known and an unknown email read the same text, and only the known one gets a mail | passed | [png](2026-12-31-portal-auth/forgot-sent.png) |
| AC10 | AC10 the first of two reset links is refused, the second works, and ends after 30 minutes | passed | [png](2026-12-31-portal-auth/dead-link.png) |
| AC11 | AC11 a scanned link still works, and a second save is refused | passed | [png](2026-12-31-portal-auth/reset-done.png) |
| AC12 | AC12 a finished reset ends both sessions, sends a notice, and opens the sign-in | passed | – |
| AC13 | AC13 an account from Google gets a password, and both ways of sign-in work | passed | [png](2026-12-31-portal-auth/google-only-account.png) |
| AC14 | AC14 a new email continues with Google to the home page without a mail | passed | – |
| AC14 | AC14, AC17 the Google button works right after a confirmation | passed | – |
| AC15 | AC15 a linked identity with a changed email opens the same account with its old email | passed | [png](2026-12-31-portal-auth/google-only-account.png) |
| AC16 | AC16 an unverified Google email makes no account and no session | passed | [png](2026-12-31-portal-auth/google-unverified.png) |
| AC17 | AC14, AC17 the Google button works right after a confirmation | passed | – |
| AC17 | AC17, FU10 an account with a password links after it, and then asks nothing | passed | – |
| AC18 | AC18 another identity with the email of a Google account without a password is refused | passed | [png](2026-12-31-portal-auth/google-other.png) |
| AC19 | AC19 the fourth reset request of an hour shows the same answer and sends nothing | passed | – |
| AC21 | AC21 a password change in one session ends the other one | passed | [png](2026-12-31-portal-auth/account.png) |
| AC23 | AC23 a cancel at Google comes back to the sign-in with a notice | passed | – |
| AC23 | AC23 a used Google return opened again says that the time ran out | passed | [png](2026-12-31-portal-auth/google-cancelled.png) |
| AC24 | AC24 another identity with the email of a linked account is refused | passed | – |
| AC26 | AC26 a double click sends one mail, and a request 61 seconds later a new one | passed | – |
| AC27 | AC27 an address that Google does not own registers by mail first, then links | passed | – |

AC5, AC7, AC8, AC20, AC22, and AC25 have backend tests only (module README → Acceptance criteria). They need hours, or they would lock the run out.

## 7b — exploratory run

Agent: claude:sonnet, new session, prompt `.agents/prompt-uat-explore.md`, no diff given. Orca browser, watched by the user.
It ran AC1, AC3, AC4, AC8, AC9, AC11 to AC14, AC16, AC17, AC21, AC23, AC26, AC27 and AB1, AB2, AB3, AB6, AB11, AB18: all passed, and no attack worked.
Blocked: AC6 and AC20 (time, own lock), AC18 (the identity was already used; 7a covers it), AB13 (no id to change in the screen; a backend test covers it).

Findings:

- X1 (medium): a very long name covers the top bar → accepted: fixed in `bc7f6c9`
- X2 (medium): a Google page opened again with Back says that Google cannot be reached → accepted: fixed in `f963b1a`, case "AC23 a used Google return"
- X3 (low): "Konfirmasi email ini dulu" does not say which email → accepted: fixed in `8745103`
- X4 (low): English text and a useless button on the 404 page → accepted: fixed in `c85ee9d`
- X5 (low): a locked person does not learn to wait → accepted: the refusal always names the 15 minutes, `8745103`
- X6 (low): no button to send a mail again → accepted: fixed in `583bd17`. The link back for a signed-in person is a follow-up
- X7 (low): the title of the dialog flickers while it closes → accepted: fixed in `14be0af`. The work found that "Batal" submitted the form; fixed in the
  shared component. The password fields stay empty after a refusal on purpose. The focus after the end of a session is a follow-up
- X8 (low): the name field of a confirmation can hold the text of a stranger → rejected: the owner of the mailbox sees and changes it before the account
  exists, and no mail holds it (BR26)

## Runs

| Run | Commit | Cases | Passed | Failed | Untraced |
|---|---|---|---|---|---|
| 1 | cb7fe00 (web), 96b2d67 (API) | 25 | 25 | 0 | 0 |
| 2 | 29ff48d (web), a85cdb3 (API), the code of the merged e70c394 | 26 | 26 | 0 | 0 |

Not tested: the real Google. It needs the OAuth client of the owner (plan N6).

## Evidence check

- [x] Each PNG was looked at: no password, token, cookie, or reset link is visible.
- [x] No trace, HTML report, or JSON file was committed or uploaded.
- Videos: 65 files of about 0.1 MB. They stay in `.uat/portal-auth/` of the frontend worktree until the cleanup. Nothing was uploaded.
