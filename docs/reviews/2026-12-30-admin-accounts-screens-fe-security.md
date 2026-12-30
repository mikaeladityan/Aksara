## Frontend Security Review — accounts and organization screens

Target: branch `feature/admin-accounts-screens-fe`, base `71a6da3`, reviewed at `b79021d`. Reviewer: the coordinating session.

Entry points reviewed: 26.

| Route | Methods | Key check |
|---|---|---|
| `/bff/accounts`, `/bff/divisions`, `/bff/positions` | POST (read) | the list operation, before the body |
| `/bff/accounts/[id]`, `/bff/divisions/[id]`, `/bff/positions/[id]`, `/bff/permissions` | GET | the detail operation, in the feature function |
| `/bff/options/[kind]` | GET | the options operation, before the query |
| `/accounts` | `create` | `POST /admin/accounts` |
| `/accounts/[id]` | `edit`, `move`, `suspend`, `reactivate`, `unlock`, `resetPassword`, `resetMfa`, `endSessions` | the operation of each action, before the body |
| `/organization` | `createDivision`, `renameDivision`, `deactivateDivision`, `activateDivision`, `createPosition` | the operation of each action, before the body |
| `/positions/[id]` | `update`, `permissions`, `deactivate`, `activate` | the operation of each action, before the body |

### Must fix

None.

### Should fix

1. `features/organization/schema.ts`, `permissionForm`: a permission key had no maximum length (FF05). **Fixed** in `053463c`, test first: a key holds at most 100 characters.

### Checked, no issue

- Each feature function repeats `requireOperation` and checks the uuid before the id enters a path.
- No action answer holds a password. The create and reset actions blank it before every answer.
- The answers name their fields. No raw API answer reaches the browser.
- The search text of a person travels in a POST body. The option search is a GET: it holds Division and Position names only.
- Page titles name the area, not the person. The request log holds the route pattern.
- A dead session leads to the sign-in and shows no success toast, with one test per organization form.
- No `{@html}`, no `console`, no browser storage, no new environment variable, no new package. `bun audit`: no vulnerability.
- FS10, uploads, exports, SSE, and rich text do not apply: no such operation is on these screens.
