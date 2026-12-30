## Frontend Security Review — organization screens and Accounts on Roles

Target: branch `feature/admin-accounts-screens-fe`, base `8ed5e3c`, reviewed at `3989967`. Reviewer: the coordinating session.

Entry points reviewed: 21.

| Route | Methods | Key check |
|---|---|---|
| `/bff/organization`, `/bff/positions`, `/bff/roles/[id]`, `/bff/permissions` | GET | the operation, in the feature function |
| `/bff/options/role` | GET | the reference `role`, before the query |
| `/organization` load | – | `GET /admin/organization`; without the key the 403 page |
| `/organization` | 8 chart actions, 4 Posisi actions, `setPermissions`, `moveHere` | the operation of each call, before the body; `createPositionRole` checks both |

### Must fix

None.

### Should fix

None.

### Checked, no issue

- Each feature function checks the operation again and checks the uuid before the id enters a path.
- The answers name their fields. No raw API answer and no secret reaches the browser.
- The search text of a person travels in a POST body to `/bff/accounts`. The URL holds a tab or one record id. The page title names no record.
- The keys that the actor lacks are off in the dialog and in the copy; the API decides (OR6). A refusal names the keys, and the dialog marks them.
- A dead session leads to the sign-in from every new form, with a test.
- Every list and text of a form has a maximum. No `{@html}`, no `console`, no browser storage, no new environment variable, no new package. `bun audit`: no vulnerability.
- FS10, uploads, exports, SSE, and rich text do not apply.
