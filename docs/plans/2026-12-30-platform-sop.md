# Plan: Platform SOP (code standards, RBAC, live updates, import, export, print)

Date: 2026-12-30 · Branch: `feature/foundation` · Tier: Full, one track (docs and skills)
Modules: none. The code changes that follow are listed under "After this plan".

## Discovery

Status: approved 2026-12-30 (user), with the three assumptions. Tasks T1 to T7 are done; "After this plan" is open.

### Problem and impact

- **RBAC.** A task in module A needs a choice from module B, so the user must also get the read key of B.
  Positions collect keys that nobody meant to give, and the backend and the frontend drift apart. Reported
  by the owner from earlier work.
- **Import.** A large file must not slow the API for other users. Every import needs a CSV template.
- **Export and print.** The rules exist, but no code proves them, and some rules disagree.
- **Live screens.** No rule exists for a one-way live update (SSE).
- **Standards.** The rule catalogs are long. The gaps below are not covered.

Outcome: one skill per topic that a builder can follow without a decision of its own.
Success signal: an operator who may only do task A finishes task A with only the key of A.
Not in scope: product screens, MFA, a change of the feature-module folders (ADR 0006, ADR 0007 stay).

### Codebase findings

Exists:
- The registry holds four keys and one `prerequisite()` per write key (`apps/core-api/src/permission.rs`).
- The RBAC problem is in Aksara already. The account form loads its Position choice from
  `GET /admin/positions`, which needs `admin_org:read` (`docs/modules/admin-accounts/ui.md`, row "selectors").
  The module README records it as an assumption. That answer also carries key counts, Account counts, and the
  Super Admin flag, which a choice does not need.
- No import, export, print, or SSE code exists.

Defects in the current skills:

| # | Where | Defect |
|---|---|---|
| F1 | `import-pipeline` against `backend-jobs/references/long-running.md` | One checks every row in the preview, the other the first N rows. One uses the key `:import`, the other `:write` |
| F2 | `long-running.md`, index `imports_one_running_uq` | A job that dies leaves `running` behind. That row blocks every later import of the Tenant. No step ends a stale import |
| F3 | `export-csv` | A cell gets a leading `'` against formulas, and the same file must import again. No rule removes the `'`, so the data changes |
| F4 | `import-pipeline` | No CSV template, and no rule for the `;` separator or for a lost leading zero |
| F5 | `print-report` | The page number needs a CSS margin box. Chrome has it from 131; Safari has not |
| F6 | `backend-auth`, `frontend-auth` | No rule for data of another module. No check that a `/bff/*` key equals the key of its API endpoint |
| F7 | Backend catalog | No limit for the size of a file. The frontend has one (FA08) |
| F8 | D12, `frontend-forms` | A stale save is refused (409 `stale_version`), but nobody tells the user before the save. No rule covers a second tab or another user while a page is open |
| F9 | D12 | The `version` is optional in practice: an Account edit has none, so the last save wins (`docs/modules/admin-accounts/README.md` → Known limits) |
| F10 | Backend catalog | No rule for alerting (`rules/owasp.md`, A09). The steps for a migration that runs while the old version serves are in `backend-database`, but no rule id makes a review check them |

Practice:
- Indirect permission: a user reads the data of a table only through another object that the user may use.
  Microsoft, "Permissions on Database Objects",
  <https://learn.microsoft.com/en-us/dynamics365/business-central/dev-itpro/developer/devenv-permissions-on-database-objects>
- Give only the minimum privileges, review "privilege creep", and check the permission on every request.
  OWASP, "Authorization Cheat Sheet", <https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html>
- SSE without HTTP/2 allows 6 connections per browser. A comment line keeps a stream alive. MDN, "Using
  server-sent events", <https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events>
- An open SSE stream blocks the graceful shutdown of axum. <https://github.com/tokio-rs/axum/issues/2673>
- nginx buffers a stream unless the answer has `X-Accel-Buffering: no` [Likely, secondary sources].
- Bun 1.4.5 with `node:http` kept a stream open that was silent for 25 seconds (measured 2026-12-30).
- `COPY` loads many rows faster than `INSERT`; run `ANALYZE` after a large load. PostgreSQL 18, 14.4,
  <https://www.postgresql.org/docs/18/populate.html>
- A cell that starts with `=`, `+`, `-`, or `@` can run as a formula. OWASP, "CSV Injection",
  <https://owasp.org/www-community/attacks/CSV_Injection>
- Where the comma is the decimal sign, Excel uses `;` between columns [Likely, Microsoft forum].
- Page counters in the print margin: Chrome 131. <https://developer.chrome.com/blog/print-margins>

### Business rules

| ID | Rule | Example |
|---|---|---|
| BR1 | One key covers one whole task. A form never needs the key of another module | An operator with only `admin_accounts:write` and its read key creates an Account and picks a Position |
| BR2 | A choice from another module comes from an options endpoint. It returns the id, the label, and at most one hint, for active rows, 20 at a time | The Position choice shows "Staf, Keuangan". It shows no key count and no Account count |
| BR3 | The registry lists for each key the references that it may look up. An options endpoint accepts a caller whose key lists it | `admin_accounts:write` lists Position. A caller with no such key gets 403 |
| BR4 | Saving checks the chosen id again: it exists, it is active, and it is in the scope of the caller | An id of another Lembaga gives 404 |
| BR5 | A label of B inside a record of A is part of A. The link to the page of B shows only with the read key of B | The Account detail shows the Position name as text |
| BR6 | The frontend takes the key of an endpoint from the contract. It never writes a key by hand | A changed backend key changes the frontend check at the next build |
| BR7 | An SSE event says only what changed. The browser then reads the data through the normal endpoint, which checks the key | The event holds `import` and an id, no name and no score |
| BR8 | A stream ends when the session ends and when the server stops. The client falls back to polling | A revoked session loses its stream within 30 seconds |
| BR9 | Every import has a template from the API, made from the same column list as the parser | A new column shows up in the template without a second edit |
| BR10 | The parser accepts `,` and `;`, with or without a BOM, and warns about a lost leading zero | A file saved by an Indonesian Excel imports |
| BR11 | An import runs in the worker, in chunks, with a limit for the file and for parallel imports | The API answers other users while 10 000 rows load |
| BR12 | An import that stops is ended by a schedule, so the next one can start | A killed worker does not lock the Lembaga |
| BR13 | An import of an exported file changes no value | A cell `'=A1` comes back as `=A1` |

| BR14 | Every edit of a stored record sends the `version` that it read. An old one is refused, and nothing changes | Two tabs edit one Account; the second save gets 409 |
| BR15 | An open form shows a notice when its record changed elsewhere. The draft stays, and only "Muat ulang" replaces it | Tab 1 saves a Division; tab 2 shows "Data ini sudah berubah" before the user saves |
| BR16 | A list or a detail page without a draft refreshes by itself | Tab 1 adds a Division; the list in tab 2 shows it |
| BR17 | The message between tabs holds the names of the changed data only, never the data. It is ignored for another account | A sign-in with another account in tab 2 gets nothing from tab 1 |

| BR18 | The notice is a banner above the form. It does not take the focus and names no person | The user keeps typing while the banner appears |
| BR19 | Another tab of the same browser learns of a change at once. A change of another user shows when the user returns to the tab, and at most 60 seconds later while an edit form is open and visible | No SSE stream serves this |
| BR20 | An import file and its list of wrong rows are deleted 7 days after the import ends. The history keeps who, when, and the counts | On day 8 the download gives 404, and the history row is still there |
| BR21 | A print is a page that the browser prints. Chrome and Edge are the reference. The server makes a PDF only for the event backup (PO14) | An attendance list prints with page numbers in Chrome |
| BR22 | A backend source file holds at most 500 lines without its tests. A larger one splits inside its module folder | `org.rs` has 605 such lines today and must split |
| BR23 | A migration works with the old and the new version of the API. A removal comes in a later release | A renamed column is added, filled, and read first; the old one goes later |
| BR24 | A burst of errors, a failed job, and a stuck outbox send an alert. It applies when a server exists | A job that gives up sends one alert, not one per retry |
| BR25 | A database backup counts only after a test restore. It applies when a server exists | The monthly restore is on record |

### Acceptance criteria

| ID | Given / when / then | Rule |
|---|---|---|
| AC1 | Given an operator with only the Account keys, when the operator creates an Account, then the Position choice loads and the save is 201 | BR1–BR3 |
| AC2 | Given the same operator, when the operator opens the Position list or a Position detail, then 403 | BR1, BR5 |
| AC3 | Given a caller whose keys list no Position reference, when it calls the Position options endpoint, then 403; without a session, 401 | BR3 |
| AC4 | Given an options answer, when a test reads its fields, then it finds only the id, the label, and the hint | BR2 |
| AC5 | Given an id that is inactive or belongs to another Lembaga, when a form posts it, then the save is refused and nothing changes | BR4 |
| AC6 | Given a frontend file that names a key by hand, when the check runs, then it fails; given a backend handler whose documented key differs from the one it requires, then it fails too | BR6 |
| AC7 | Given an SSE event, when a test reads it, then it holds a type and an id only | BR7 |
| AC8 | Given an open stream, when the session is revoked, then the stream ends within 30 seconds | BR8 |
| AC9 | Given open streams, when the API gets the stop signal, then it exits inside its shutdown limit | BR8 |
| AC10 | Given a blocked stream, when an import runs, then the page still shows the progress by polling | BR8 |
| AC11 | Given the template of an import, when a user fills one row and uploads it, then the row is valid | BR9 |
| AC12 | Given one file with `,` and one with `;` and a BOM, when both are uploaded, then both give the same rows | BR10 |
| AC13 | Given 100 rows with 3 wrong ones, when the import ends, then 97 rows are stored and the download holds 3 rows with a reason | BR11 |
| AC14 | Given a file with 10 001 rows or more than 5 MB, when it is uploaded, then it is refused before any row is stored | BR11 |
| AC15 | Given a running import, when a second one starts in the same Lembaga, then 409; in another Lembaga it starts | BR11 |
| AC16 | Given a worker that was killed, when no progress happens for 15 minutes, then the import is `failed` and the next one can start | BR12 |
| AC17 | Given a value `=A1` or `-5`, when it is exported and imported again, then the stored value is the same | BR13 |
| AC18 | Given two tabs on one Account, when both save, then the second gets 409 and its draft stays | BR14 |
| AC19 | Given a form with a draft in tab 2, when tab 1 saves the record, then tab 2 shows the banner and keeps the draft and the focus | BR15, BR18, BR19 |
| AC20 | Given a list in tab 2 without a draft, when tab 1 adds a record, then the list shows it without a reload | BR16 |
| AC21 | Given tab 2 signed in with another account, when tab 1 saves, then tab 2 does nothing | BR17 |
| AC22 | Given an open edit form in a visible tab, when another user saves the record, then the banner shows within 60 seconds; a hidden tab sends no check | BR19 |
| AC23 | Given an import that ended 8 days ago, when its file is requested, then 404, and the history row still shows the counts | BR20 |
| AC24 | Given an attendance list of 3 pages, when Chrome prints it, then each page has the table header and its page number | BR21 |
| AC25 | Given a backend file with 501 lines without tests, when the rule check runs, then it fails | BR22 |
| AC26 | Given a migration that drops or renames a column in use, when the review runs, then it is refused | BR23 |

BR24 and BR25 get their criteria with the server setup.

### Abuse cases

| ID | Case | Attack | Expected result | Rule |
|---|---|---|---|---|
| AB1 | Harvest through options | Page through every option of another module | 20 rows per call, the scope of the caller only, a rate limit | BR2, S15 |
| AB2 | Id of another Lembaga | Post an id that the options never showed | 404, nothing changes | BR4, S09 |
| AB3 | Stream of another Lembaga | Subscribe to an import id of Lembaga B | 404, no event | BR7, S09 |
| AB4 | Many streams | Open 100 streams with one session | At most 4 open per session in each API process (4 × n with n processes, ADR 0018); each further one is 429, and that tab polls | BR8, S22 |
| AB5 | Large or false file | Upload a zip, an image named `.csv`, or 6 MB | Refused before the parse | BR11, S19 |
| AB6 | Double start | Press "Proses" twice, or in two tabs | One import | BR11, D13 |
| AB7 | Formula in a cell | Import `=HYPERLINK(...)`, then export it | The export shows text, never a formula | BR13, S18 |
| AB8 | Import without the key of the module | Post the import endpoint by hand | 403 | BR1, S01 |

### Coverage

| # | Category | Status | Source |
|---|---|---|---|
| C1 | Problem and outcome | Clear | owner, 2026-12-30 |
| C2 | Actors, permissions, Tenant scope | Clear | Q1, Q2 |
| C3 | Scope and non-goals | Clear | Q5, Q9, Q10 |
| C4 | Rules and examples | Clear | BR1–BR25, AC1–AC26 |
| C5 | Data, lifecycle, delete strategy | Clear | Q8 |
| C6 | States and transitions | Clear | Q3, BR12 |
| C7 | UX flow and list mode | Clear | Q3, Q6, Q7; the list mode stays a question per screen (FD04) |
| C8 | Edge, failure, and abuse cases | Clear | AB1–AB8 |
| C9 | Integrations and background work | Clear | ADR 0003, ADR 0013 |
| C10 | Non-functional, privacy, compliance | Clear | Q4, Q8 |
| C11 | Impact on modules and the contract | Clear | `admin-accounts`: options endpoint, Account `version`, split of `org.rs` |
| C12 | Terminology | Clear | "reference" and "options" are code terms |
| C13 | Completion signal | Clear | AC1–AC26 |

### Clarifications

#### Session 2026-12-30

- Q: Which file type does an import take? → A: CSV, with a template for each import (user)
- Q: Does the folder structure change? → A: no, feature modules stay (user)
- Q1: How does form A get a choice of module B? → A: the key of A covers it: id, label, one hint; the page of B
  stays closed (user, recommended option)
- Q2: How detailed are the keys? → A: `read` and `write`, plus a special key for a sensitive action (user)
- Q3: What happens with wrong rows in an import? → A: the valid rows go in; the wrong rows are a download with
  the reason per row (user)
- Q4: Limit of one import? → A: 10 000 rows or 5 MB, one running import per Lembaga; a load test proves it (user)
- Q5: First use of SSE? → A: progress of an import or export, and the proctor screen (user)
- The user must see a reminder when data changed and another tab was not refreshed (user) → BR14 to BR17
- ASSUMPTION: a row that exists already is skipped by default. The user can choose "Perbarui" in the import.
- Q6: Form of the notice? → A: a banner above the form (user)
- Q7: How fast does a change show? → A: same browser at once; another user on return to the tab and every 60
  seconds while an edit form is open. No SSE (user, recommended option)
- Q8: Life of an import file? → A: 7 days; the history stays (user)
- Q9: Print? → A: from the browser, Chrome and Edge as the reference; a server PDF only for the backup (user)
- Q10: Extra standards? → A: all four: file size, alerts, safe migrations, tested backups (user)
- ASSUMPTION: an import without progress for 15 minutes counts as dead. Its stored rows stay; a new upload
  skips them.
- ASSUMPTION: the numbers 60 seconds, 30 seconds, 15 minutes, 7 days, and 500 lines are defaults, not
  measurements. The load test of the first import checks the limits of Q4.

### Ready

Ready: 2026-12-30, user. The three assumptions stand as defaults.

## Design

### Approach

Two new skills that cover both sides, because the drift happens between them. The other topics stay in
the skills that own them. Each rule gets an id in the catalog, and a script checks it where a script can.

| Topic | Home |
|---|---|
| Keys, references, options endpoint, frontend checks | new skill `rbac`; ADR 0017 |
| SSE, polling, second tab, stale notice | new skill `live-updates`; ADR 0018 |
| Import with template | `import-pipeline`, rewritten; `long-running.md` keeps the job part only |
| Export, print | `export-csv`, `print-report`, corrected |
| Rules | backend and frontend catalogs |
| Alerts, backups | new page `docs/conventions/operations.md` |

`backend-auth` and `frontend-auth` keep tokens, sessions, and cookies. Their key checklists move to `rbac`.

### D1. RBAC (BR1–BR6)

```mermaid
flowchart LR
  K["key admin_accounts:write"] -->|"lists"| R["reference: Position"]
  R --> O["GET /admin/positions/options"]
  O -->|"id, label, hint"| F["Position choice in the Account form"]
  K -.->|"403"| L["GET /admin/positions"]
```

- The registry in `permission.rs` gets an enum `Reference` and a function `references()` for each key. The
  match is exhaustive, so a new key must answer the question "which choices does this task need?".
- An options endpoint passes when one key of the caller lists the reference, or when the caller holds the
  read key of that module. It takes `q`, or up to 20 `ids` for a choice in the URL. A stored
  choice brings its label in its own record.
- The answer has a fixed shape: `id`, `label`, `hint`. A reference to people (Accounts, participants) needs a
  reason in the module README.
- Keys per module: `read`, `write`, and one key per sensitive action. No key per button.
- Each API operation documents its key as `x-permission`. A script compares it with the `require` call. The
  client build turns it into a typed map. The frontend asks for the operation, not for a key:
  `requireOperation(event, "POST /admin/accounts")` and `can(actor, "POST /admin/accounts")`.
- The permission editor shows under each key which choices it opens, from the same registry.

Rejected: one options endpoint per consumer module. It repeats the same query and gives the frontend
several caches for one choice.

### D2. Live updates (BR7, BR8, BR14–BR19)

| Need | Channel |
|---|---|
| The own tab after a save | invalidate the query keys |
| Another tab of the same browser | `BroadcastChannel`: account id and query keys only |
| Another user, page without a draft | refetch when the tab gets the focus |
| Another user, open edit form | the detail query runs every 60 seconds while visible; a new `version` shows the banner |
| Progress of an import or export, proctor screen | SSE, with polling as the fallback |

- SSE source: PostgreSQL `LISTEN/NOTIFY`. It sends at commit and adds no service. Each API process holds one
  listener and shares it. Look again when the load test of the proctor screen says so.
- The payload is a type and an id. After a connect or a reconnect, the client reads everything once, so the
  server keeps no event history.
- One stream per tab, at most 4 per session and API process (a further one is refused), closed while the tab is hidden. A comment every 15 seconds. The
  session is checked every 25 seconds. A stream ends after 15 minutes and reconnects.
- A stop signal ends the streams first; otherwise the graceful shutdown waits for them.
- The browser talks to the BFF, and the BFF passes the stream on. Both send `X-Accel-Buffering: no`. The
  public proxy needs HTTP/2, because a browser allows 6 connections without it.

Rejected: WebSocket (two-way, not needed), the experimental broadcast plugin of TanStack Query (it sends the
data itself between tabs, against BR17).

### D3. Import (BR9–BR13, BR20)

```mermaid
stateDiagram-v2
  [*] --> previewed: file checked, nothing written
  previewed --> pending: user confirms
  pending --> running: worker starts
  running --> done: last chunk
  pending --> failed: 15 minutes without progress
  running --> failed: error, or 15 minutes without progress
```

- One column list per import in the backend: name, required, type, example. The template, the parser, the help
  text on the upload page, and the export all read it.
- The template holds the header row only. The page shows an example per column. An example row in the file
  would be imported by mistake.
- Files that Aksara writes use `;` and a BOM, so an Indonesian Excel opens them in columns. The parser reads
  `,` and `;`, and Windows-1252 when the text is not UTF-8.
- A code column (participant number, NISN) names its length. A shorter number gets a warning about lost zeros. A
  value such as `1,23E+09` is a wrong row.
- The preview checks all rows inside the limits of BR11. At most 2 previews run at once per API process.
- The worker takes 500 rows per transaction, 2 imports at once for the whole system. Each chunk writes only
  while the status is `running`, so an import that was ended cannot continue.
- A schedule ends dead imports every 5 minutes and deletes old files each night.
- Key: `<module>:import`, because an import is a sensitive action (Q2).
- Export adds one `'` to a text cell that starts with a formula sign, also after existing `'` signs. Import
  removes exactly one. So every value survives the round trip.

### D4. Print (BR21)

The page number uses the CSS margin box. The page also prints the document title and the print time in its
own header, so a browser without margin boxes still gives a usable paper.

### D5. New and changed rules

| Id | Rule in short | Checked by |
|---|---|---|
| S27 | A task never needs the key of another module; choices come through a reference | review, HTTP test |
| H08 | Each operation documents its key, equal to `require` | script |
| D12 (change) | `version` is required on every edit of a stored record | review, T07 |
| D15 | A migration works with the old and the new release | review |
| C06 | A long stream has a limit, a session check, and an end at shutdown | test |
| J11 | A stored run without progress is ended by a schedule | test |
| G16 | A source file has at most 500 lines without tests | script |
| FS12 | The frontend asks for an operation; no key by hand | script |
| FD10 | After a mutation, other tabs learn the changed keys, never the data | test |
| FD11 | An open edit form watches its record and shows the banner | test |
| FD12 | SSE only for the screens that `ui.md` names; polling as the fallback | review |
| DS-M09 | The text, place, and behavior of the banner | review |

G16 starts with a list of the five files that are too long today, each with its present size as the limit. The
list may only shrink. (The first count named three files; the script found five, all in `admin/accounts`.)

## Tasks

| # | Track | Layer | Files | REQUIRED SKILL | Rules | Verification | Depends |
|---|---|---|---|---|---|---|---|
| T1 | docs | rules | `docs/architecture/`, both `references/rules.md` with details, `docs/DESIGN.md` | `backend-dev-flow`, `frontend-dev-flow` | D5 | `bun run check:refs` | – |
| T2 | docs | skill | `.agents/skills/rbac/`, `backend-auth`, `frontend-auth`, `frontend-api-client`, `backend-endpoint` | `skill-creator`, `backend-auth`, `frontend-auth` | BR1–BR6 | `bun run check:refs`, `bun run check:workflow` | T1 |
| T3 | docs | skill | `.agents/skills/live-updates/`, `frontend-forms`, `frontend-route` | `skill-creator`, `frontend-forms`, `frontend-route` | BR7, BR8, BR14–BR19 | `bun run check:refs`, `bun run check:workflow` | T1 |
| T4 | docs | skill | `.agents/skills/import-pipeline/`, `backend-jobs/references/` | `import-pipeline`, `backend-jobs` | BR9–BR13, BR20 | grep: no rule of F1–F4 left twice | T1 |
| T5 | docs | skill | `.agents/skills/export-csv/`, `.agents/skills/print-report/` | `export-csv`, `print-report` | BR13, BR21 | `bun run check:refs` | T4 |
| T6 | docs | scripts | `check-backend-rules.ts`, `verify-greps.ts`, and their tests | `backend-verify`, `frontend-verify` | G16, H08, FS12 | the script tests, red first | T1 |
| T7 | docs | wiring | `AGENTS.md`, `docs/conventions/operations.md`, module templates, review skills, skill descriptions | `module-documentation` | BR24, BR25 | all repo checks and script tests | T2, T3, T4, T5, T6 |

- H08 and FS12 have no code to check yet. T6 tests them with fixtures. H08 starts to fail a handler only when the
  file uses `x-permission`; the follow-up below removes that condition.
- The list of skill descriptions has 17 free characters. T7 shortens the three longest ones to make room for two.

### After this plan

The order that the owner agreed to: this plan, then MFA, then these code changes, all before the Admin screens.

1. `admin-accounts`: options endpoints for Position and Division, and `references()` in the registry.
2. Account `version` (migration, contract, 409).
3. Split `service/org.rs`, `service/accounts.rs`, `repository.rs`, `handlers.rs`, and `dto.rs`; empty the G16 list.
4. `x-permission` on every operation, and the typed map in `packages/api-client`. Then H08 also fails a file that
   documents no key at all: remove the early return in `contractKeyErrors`, with its test.

SSE, import, and export code come with the first feature that needs them.

## Ownership

| Track | Owner | Worktree / branch | May write | Must not write |
|---|---|---|---|---|
| docs | main executor | `feature/foundation` | `.agents/`, `docs/`, `AGENTS.md`, `CLAUDE.md`, `scripts/` | `apps/`, `packages/`, `crates/` |

## Execution Context

- Execution mode: `1` (Full execution)
- Session environment: `Env: local-dev · Harness: cli`
- Transport: `inline`
- Doc reviewer: `none` (the review at the end covers the documents)
- Main executor: Claude Code, this session (user)
- Parallel executors: `none` (one track)
- Code reviewer: Codex CLI, `gpt-6-luna`, effort high (user), once at the end, read-only
- Finish: commit on `feature/foundation`; no merge
- GitHub tracking: `no` (no remote)
- UAT: `n/a — no screen changes`
- Team mode: `solo`
- Contract SHA: `n/a`

## Ledger

| Stage | Task | Agent:model | Commit in → out | Command | Exit | Evidence |
|---|---|---|---|---|---|---|
| Plan | – | Claude Code | – | start bundle | – | approved 2026-12-30 (user) |
| Build | T1 | Claude Code | `3ae080a` → `f089108` | `bun run check:refs` | 0 | ADR 0017, 0018; 11 new rules, D12 changed |
| Build | T2, T3 | Claude Code | `f089108` → `4e71527` | `check:refs`, `check:workflow` | 0 | registry, hub, tab channel, and SSE client examples compiled and run in scratch |
| Build | T4, T5 | Claude Code | `4e71527` → `a923b62` | `check:refs`, `check:workflow` | 0 | CSV functions tested with a round trip |
| Build | T6, T7 | Claude Code | `a923b62` → `77e4109` | script tests | 0 | red first: 7 failing tests, then all pass |
| Review | rounds 1–4 | Codex `gpt-6-luna` high | `77e4109` → this commit | `codex exec -s read-only` | REVISE | `docs/reviews/2026-12-30-platform-sop-design-r1.md` to `r4.md` |
| Review | round 5 | Codex `gpt-6-luna` high | all fixes | `codex exec -s read-only` | APPROVED | `docs/reviews/2026-12-30-platform-sop-design-r5.md` |

## Record

UAT: n/a — no screen changes
Lessons: L001
