# UAT: admin sign-in

Date: 2026-12-30 · Branch: `feature/admin-sign-in` · Plan: [admin sign-in](../plans/2026-12-30-admin-sign-in.md)
Result: passed · Sign-off: UAT ok, 2026-12-30

## Environment

- Database: `aksara_dev_uat_admin_sign_in` (`bun scripts/uat.ts guard` → ok) · Redis index 10
- API 3100, no worker, web app: admin-web 5184
- Browser: Playwright 1.66.1 Chromium, headless · Viewports: 1280x800, 390x844, light and dark
- Fixture accounts: `uat-admin@example.test`, one `uat-<n>@example.test` per test, `uat-coba@example.test` for the owner

## 7a — scripted cases

`apps/admin-web/e2e/`, 21 cases in two viewports, commit `b27277c`: AC1, AC4 to AC7, AC10, AC12 to AC15. The axe check covers every screen in both themes.

## 7b — exploratory run

Skipped: no separate agent explored the screens. The coordinator walked the screens by script, and the owner tried them by hand.

## Runs

| Run | Commit | Cases | Passed | Failed | Untraced |
|---|---|---|---|---|---|
| 1 | `b27277c`, builder, one worker | 42 | 42 | 0 | 0 |
| 2 | `b27277c`, 4 workers | 42 | 41 | 1 | 0 |
| 3 | `b27277c`, AC10 alone | 2 | 2 | 0 | 0 |

Run 2: two parallel cases of the same admin used one TOTP code. A parallel run needs its own account for AC10.

## Evidence check

- No picture or video is committed: they stay below `.uat/`.
