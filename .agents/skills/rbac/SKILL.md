---
name: rbac
description: 'Permission keys across backend and frontend: which keys a module gets, a choice from another module without its read key, options endpoints, requireOperation, can(), permission matrix. Use for "izin", "RBAC", "tambah permission", "kenapa 403".'
---

# RBAC (backend + frontend)

One key finishes one task. A person who may create A can finish A, also when the form needs a choice from B.
The page of B stays closed. Decision: ADR 0017. Rules: S01, S14, S27, H08, FS01, FS12.
Tokens and sessions belong to `backend-auth` and `frontend-auth`.

**State on 2026-12-30:** built in the API and in `packages/api-client`. Copy the options endpoints of
`apps/core-api/src/modules/admin/accounts/`. `requireOperation` and the combobox come with the first screen.

| Reference | Read when |
|---|---|
| `references/backend.md` | You add a key, a reference, or an options endpoint |
| `references/frontend.md` | You gate a `/bff/*` handler, a form action, a page, or a button |

## 1. Choose the keys

| Key | Covers |
|---|---|
| `<module>:read` | list, detail, and search |
| `<module>:write` | create, edit, activate, deactivate, and the normal steps of the work |
| `<module>:<action>` | one sensitive action (S14, S18): `import`, `export`, `publish`, `refund`, `void`, a role change |

- Ask for each new key: does a real person get this one without the other? If not, it is one key.
- No key per button, per field, or per screen. No key for a choice in a form.
- A write key and an action key need the read key of the same module (`prerequisite()`). Never a key of
  another module.
- The Portal maps its five fixed roles to keys in code (ADR 0015). The API checks the key, never the role.

## 2. Find what the task needs from other modules

Walk through the task on the screen, from open to saved. Put each foreign piece in one row:

| The screen needs | Solution |
|---|---|
| To choose a B | a **reference**: the options endpoint of B |
| The name of the B that A already holds | a join in the answer of A. It is data of A now |
| A number or a status of B to decide the save | the service of A calls the service of B (A02). The browser gets the result only |
| A list or detail of B to read | this is another task: the read key of B, or a link that shows only with that key |

Write the rows into the module README → Actors and permissions, column `References`.

## 3. Decide what a reference shows

`id`, `label`, and at most one `hint` that tells two equal names apart. No count, no status, no contact data.

- A reference to people (Accounts, participants) needs a reason in the README. The hint holds no email.
- A sensitive B, for example a system Role, is left out for a caller who may not choose it.

## 4. Build order

1. Matrix in the README and `ui.md`: role × action, every cell `allow` or `deny`.
2. Keys, `references()`, and the options endpoint (`references/backend.md`).
3. Contract: `x-permission` or `x-reference` on each operation, then regenerate the client.
4. BFF, page, and buttons ask for the operation (`references/frontend.md`).
5. Tests of §5.

## 5. Tests

- [ ] An actor with only the keys of the task finishes it: opens the form, loads each choice, and saves.
- [ ] The same actor gets 403 on the list and the detail of each other module.
- [ ] No session is 401. A key that lists no such reference is 403 on the options endpoint.
- [ ] An options answer has the three fields only (assert the exact JSON keys).
- [ ] A chosen id that is inactive, unknown, or of another Lembaga is refused, and nothing changes.
- [ ] Each protected operation has its 403 test (T02).

## Common mistakes

| Mistake | Do instead |
|---|---|
| Give the user the read key of B so that a form works | A reference |
| Point a combobox at the list endpoint of B | The options endpoint |
| "The Role also holds the other key" as an assumption | A reference; the assumption breaks with the next Role |
| Write a key as text in the frontend | `requireOperation`, `can` with the operation |
| Trust an id because it came from the options | Check it again in the save |
| Hide a button and call it safe | The API check is the control; the button is UX |
