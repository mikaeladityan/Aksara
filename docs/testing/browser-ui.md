# Browser and UI Verification

Use this recipe for changes to a route, component, form, table, dialog, permission visibility,
or responsive behavior. The visual rules come from `docs/DESIGN.md` and the `frontend-ui` skill.
The token values come from `packages/ui/src/styles.css`.

## Browser runs (FQ06)

This section owns the browser run rule. Skills point here.

Run Playwright without asking. This covers the Vitest `browser` project, a visual check, the UAT
phase (7a and 7b), and E2E against a throwaway `_uat_` database. One case still asks:

- **E2E that writes to another database** (the dev database holds real work): before the run,
  ask once with the scope of its writes. Ask exactly
  `E2E ini menulis ke database <name>: <cases>. Lanjut? (yes/no)`. A missing, negative, or
  unclear answer → skip and record `Browser verification: skipped — not confirmed`.
- When this machine has no Playwright MCP yet, ask before the install, once:
  `Install Playwright MCP (@playwright/mcp via bunx)? ya / tidak`. Without it, record
  `7b: skipped — no MCP install`.
- The UAT phase runs when its trigger holds (§ UAT phase). The **UAT sign-off** on the result
  is still the user's (§ 7c); a run never replaces it.
- Before running, write the case matrix: id, actor and permissions, fixture data, read or write,
  steps, expected UI and API result, viewport. Treat every write outside a `_uat_` database as
  destructive. UAT runs against its own database (§ UAT phase).
- Run the whole matrix in one server and browser lifecycle. On failure, capture the URL, the
  visible state, console errors, and the failing request. Fix, then rerun the affected cases.
- Before the CODE review, check a third-party visual widget in a production build with the real library.
- Measure text fit in Chromium with the built app CSS; a component test may load no Tailwind.
  Compare `scrollWidth` with the free space, never `clientWidth`.

## Sessions per app

- `apps/admin-web` signs in for real (`docs/modules/admin-auth/`). Make the account with
  `bun run --cwd apps/core-api create-admin <email> "<name>"` on the development or a temporary database,
  sign in through `/login`, and record the account and the database in the evidence.
- Never add a development bypass or a fake session to reach a protected screen.

## Setup

1. Check the host services: `pg_isready && redis-cli ping` (`AGENTS.md` → Local setup).
2. Start the API: `bun turbo dev --filter=core-api`.
3. Start the web app: `bun turbo dev --filter=<app>` (`API_URL` in `apps/<app>/.env`).
4. Open the affected route with an account whose permissions match the case. Record the role
   or permissions, the fixture data, and the URL.
5. If a browser is not available, run `bun run check` in `apps/<app>` and report browser
   verification as `unavailable`, not as a pass.

Record how the session was created for the check (account, database, browser).

## Verification matrix

| Area | Check |
|---|---|
| Viewport | Compact (390px), medium (820px), and expanded (1440px) when the layout changed; 320px for the minimum width; light and dark theme |
| Navigation | Route entry, active sidebar item, back and refresh, direct URL, list state kept in the URL |
| States | Navigation pending, success toast, empty, validation error, API error, disabled while submitting |
| Permission | Actions without permission are hidden; the direct URL or action still returns 403 |
| Form | Labels linked, keyboard order, visible focus, message at the field, submit and retry, no browser bubbles |
| Table | Header and cells readable, horizontal scroll inside the container, URL-driven sort and filter, "Next" / "First page" |
| Responsive | No clipped actions, dialogs inside the viewport, touch targets large enough |
| Accessibility | Role and name, dialog focus trap, Escape closes, contrast, screen-reader text |
| Print | Only when the scope prints: A4 preview, repeated header, readable grayscale |

Check only the states that the change touches. Always include loading, error, and empty for a
data view.

## Evidence format

```text
Route: /event-packages?status=active
Account: fixture "staff"; event_packages:read (no event_packages:write)
Viewports: 390x844, 820x1180, 1440x900
Browsers: Chromium 141
States: navigation pending, empty, populated, write actions hidden, direct `/bff/*` call → 403
Evidence: screenshot <path> | browser unavailable (<reason>)
Result: pass | fail | blocked
```

A `__Host-` or `Secure` cookie on `http://localhost` is proven only in the browsers named.
Mark every other browser unverified.

For a presentation-only change, a component test is not required. If there is a concrete
behavior risk (submit, permission gate, keyboard, conditional rendering), add a test in the
lowest layer that covers it (`frontend-testing`). Do not add snapshots for coverage.

After the run, remove the artifacts that this run made (`test-results/`, `playwright-report/`). Ask before a
recursive delete under `apps/` (flow §8.1).

## UAT phase

The acceptance check before the PR (`docs/architecture/0009-uat-phase.md`). It runs when a job
changes a route, screen, form, or user flow in a web app, after the CODE
review is `APPROVED`. Every other job records `UAT: n/a — <reason>`.

### Environment

1. **Database and Redis.** Use one throwaway database `aksara_dev_uat_<topic>` and a free Redis index
   (`redis-cli client list` shows the used ones). A new worktree needs a copy of the `.env` files. Run
   `createdb <name>` (it asks), then `env DATABASE_URL=… bun run --cwd apps/core-api migrate`.
2. **Guard.** Run `env DATABASE_URL=… bun scripts/uat.ts guard`: it exits 1 unless the name has `_uat_`.
   Start every UAT process with the same `env DATABASE_URL=… REDIS_URL=…`.
3. **Servers.** Start the API, the worker, and the app on the ports of the plan. The listener on each port
   must be a process of this worktree (`lsof -iTCP:<port> -sTCP:LISTEN`). Under the harness `orca`, Orca
   starts them (flow §2.0a).
   Set `ADDRESS_HEADER` on the web server only for 7a: a browser without a proxy does not send the header, and
   every sign-in then answers 500 (L014).
4. **Host.** Two `localhost` apps share one cookie jar, because cookies ignore the port. Serve parallel
   worktrees on `http://<topic>.localhost:<port>` and set the app origin to it.
5. **Accounts** are synthetic (`uat-<n>@example.test`). The Internal Admin comes from
   `env DATABASE_URL=… MFA_KEY=… UAT_TOPIC=<topic> bun run --cwd apps/core-api uat-seed-admin`, which refuses any
   database that is not a local `_uat_` one. The password and the TOTP secret go
   only to `.uat/<topic>/admin.env`, which the
   specs read, and to the 7b prompt. Never put it in a command, a report, or a pseudo-terminal.

### 7a — scripted cases

- A test title starts with its plain `ACn` tags: `test('AC3 shows the dashboard', …)`. A test without a tag
  is `untraced` and is not a pass.
- Each assertion fails when the behavior is missing. For an absence ("no toast"), break the code once and
  see the case fail.
- A case of a confirm question presses both buttons, and checks the address and the page after each one (L013).
- Locate by role and accessible name, from the rendered component, not from a wireframe.
- Each spec creates its own rows and finds them by search. Never assume an empty table or a first row.
- Run `bun run --cwd apps/<app> check` after a spec edit: the Playwright run checks no types.
- Run `env <UAT values> UAT=1 UAT_TOPIC=<topic> bun run --cwd apps/<app> test:e2e e2e/<name>.spec.ts`. The
  config records video, screenshot, and trace under `.uat/<topic>/<app>/`.
- `bun scripts/uat.ts matrix .uat/<topic>/<app>/results.json` prints the AC rows of the report.

### 7b — exploratory run

Launch a new subagent with `.agents/prompt-uat-explore.md`. Give it the `ACn` and `ABn` rows,
the app URL, and the fixture accounts. Never give it the diff, the plan, or the builder's notes.
It returns findings with screenshots. Start 7b only after the 7a run ends; never run both at
once with one account. The harness (flow §2.0a) picks its browser:

- **Harness `orca` with a desktop (Live QA).** 7b drives the Orca browser while the user
  watches. Open the tab first:
  `orca tab create --url <app URL> --focus --json`. Give the subagent its `browserPageId` and
  the browser variant of the prompt. 7a stays the Playwright CLI run: it is the repeatable,
  committed AC check. Live QA replaces the MCP run, not 7a.
  Serve the apps on the topic host of Environment step 3.
- **Harness `cli`, or no Orca desktop.** 7b uses the Playwright MCP tools (`.mcp.json`). Without the MCP
  install, record `7b: skipped — no MCP install`.

Name the rate limits of the screens in the brief, so the agent can tell a limit from a defect. 7a and 7b
share the per-IP sign-in limit (20 per 15 minutes): wait, or delete that one counter key on the UAT Redis
index. Never run `FLUSHDB`.

### Failures

A failed 7a case or an accepted 7b finding goes back to the builder, through `bug-fix` §3–§6.
Rerun only the affected cases. The report keeps every run in its `Runs` table.

### Evidence

- Commit the report `docs/uat/YYYY-MM-DD-<topic>.md` (from `docs/uat/template.md`) and its PNG files in
  `docs/uat/YYYY-MM-DD-<topic>/`. Stage them by path.
- Look at every PNG and video before the commit: no password, token, cookie, or personal data. State this
  check in the report. A case about an image passes only when the image decodes.
- A trace, an HTML report, and a JSON result never leave `.uat/`: a trace holds cookies and typed values.
  Never record a video with the action overlay.
- Without a remote, a video stays in `.uat/<topic>/` and the report names its path. With a remote, upload it
  with `bun .agents/skills/github-tracking/scripts/gh.ts release upload --topic <topic> --file <path>` under
  a case name, and link the URL.
- `bun .agents/skills/design-board/scripts/render-board.ts --uat docs/uat/<file>.md --open` shows the report
  with its images. The Markdown file stays the record.

### 7c — sign-off

One message to the user: the report path, the board path, the AC matrix, and the findings, then
`UAT ok? ya / revisi <apa>`. Record the answer in the plan's `## Record` as
`UAT sign-off: <answer>, YYYY-MM-DD`. It is part of the end stop.

### Cleanup

`branch-finish` §7 drops the UAT database and deletes `.uat/<topic>/`. Under Orca, close the
Live QA tab (`orca tab close --page <browserPageId> --json`) and the UAT server terminals. For a closed, unmerged
PR, it also runs `gh.ts release delete-asset --topic <topic>`.
