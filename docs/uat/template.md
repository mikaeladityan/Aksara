# UAT: <topic>

Date: YYYY-MM-DD · Branch: `<prefix>/<name>` · Plan: [<plan>](../plans/<plan>.md)
Result: passed | failed | skipped — <reason> · Sign-off: <UAT ok | revisi …, YYYY-MM-DD | pending>

## Environment

- Database: `aksara_dev_uat_<topic>` (`bun scripts/uat.ts guard` → ok) · Redis index <n>
- API <port>, worker (`MAIL_TRANSPORT=file`), web apps: <app> <port>
- Browser: Playwright Chromium <version>, headless · Viewports: <list>
- Fixture accounts: <email per persona; never a password>

## 7a — scripted cases

Rows from `bun scripts/uat.ts matrix .uat/<topic>/<app>/results.json`. An `untraced` row is not
a pass.

| AC | Test | Result | Screenshot | Video |
|---|---|---|---|---|
| AC1 | <test title> | passed | [png](YYYY-MM-DD-<topic>/<file>.png) | [webm](<release asset URL>) |

## 7b — exploratory run

Agent: <agent:model>, new session, prompt `.agents/prompt-uat-explore.md`, no diff given.
<copy the subagent's table>

Findings:

- X1 (<severity>): <seen> → <accepted: fixed in <sha> | rejected: <evidence>>

## Runs

One row per run. A rerun lists only the affected cases.

| Run | Commit | Cases | Passed | Failed | Untraced |
|---|---|---|---|---|---|
| 1 | <sha> | <n> | <n> | <n> | <n> |

## Evidence check

- [ ] Each PNG and video was checked: no password, token, cookie, or reset link is visible.
- [ ] No trace, HTML report, or JSON file was committed or uploaded.
- Video size: <MB per video, from `ls -l`>
