---
name: backend-auth
description: 'Backend authentication and scope: PASETO tokens, session middleware, Actor, is_system, Tenant and ownership scope (IDOR), bearer security in OpenAPI, 401/403 tests. Use when you touch tokens, sessions, or scope. For permission keys use rbac.'
---

# Authentication and Authorization

Rules: S01 (explicit `require` in every protected handler), S05 (scope checks), T02 (401/403
tests). Code: `references/implementation.md`. Test helpers: `../backend-testing/references/http-helpers.md`.

## How a request is authorized

```
Authorization: Bearer <PASETO v4.local token that holds only the session id>
  → authenticate_admin middleware (modules/admin/auth, on /admin and /admin/* only, S20):
        no header → continue without Actor
        bad header, bad token, revoked, idle, expired, or suspended → 401
        live session → one query loads session + Account + Role + permission keys;
                       the Actor (is_system = false) and AdminSession go into the request
  → handler extracts `AdminSession` (or `actor: Actor`):  none → 401
  → actor.require(Permission::X)?:   missing permission → 403
  → service: scope check if data belongs to an owner (S05) → 404 when out of scope
```

Permissions come from Postgres on every request, so a revoke or a permission change applies at the
next request. Design and rules: `docs/modules/admin-auth/`. A new identity (Portal, Exam) adds its own
middleware on its own route group and audience (S20); it never reuses the admin one.

Public endpoints (login, health) do not extract the caller. Every other endpoint extracts the identity of
its route group: `Actor`, or the session type that carries it (`AdminSession` on `/admin`).

**S01 exception, authenticated-only.** A self-service handler ("my profile", "change my
password", "my sessions") extracts the caller (`Actor`, or `AdminSession` on `/admin`) and skips
`require`. It must read or write only the caller's own rows, and a row of another user returns 404
(S05). The owner id is `actor.user_id()`; on `/admin` it is `session.actor.user_id()`, and a session row
is scoped by `session.session_id` as well. Use the exception only when no permission key fits. Comment
the handler. Tests: 401 without a token, and own-row scope. No 403 test.

## Permission keys

A new key, a gate on an endpoint, or a choice from another module: use the `rbac` skill
(`.agents/skills/rbac/references/backend.md`). Mutating service methods receive `&Actor` for the audit and
the scope check. Data with an owner answers `NotFound` out of scope, so the response does not confirm the id.

## Auth tests (checklist C)

`TestApp::admin_token(email, all_permissions, keys)` inserts a Division, a Position, and a Role with these raw
keys, an active `Account`, and a live session, then issues a real token. There is no token for a
system actor.

- [ ] No token → 401.
- [ ] Token **without** the permission and with `is_system = false` → 403. A system token
      bypasses `require`, so it can never prove a 403. (Not for an authenticated-only endpoint:
      it has no permission. Test 401 and own-row scope instead.)
- [ ] Token with exactly the needed permission → success. Do not use a system token for the
      happy path of a permission test; it hides a wrong permission choice.
- [ ] Scope: actor of region A reading a record of region B → 404. `is_system` bypasses
      `require`, never the Tenant scope (S09).
- [ ] A sensitive action (refund, void, role change) has its own permission key, not `write` (S14).
- [ ] An actor who lacks one key of the target Account → 403 `permission_not_held`.
- [ ] No human actor has `is_system = true`. Grant every right through the module's data model.
      A bypass hides a person as a job in the audit log.

## Common mistakes

| Mistake | Result | Fix |
|---|---|---|
| Handler forgets `require` | Any logged-in user can call it | `require` first; 403 test per endpoint |
| `require(EventPackagesRead)` on a write endpoint | Read-only users can write | The key table of `rbac` §1 |
| 403 test uses `is_system: true` | Test passes for the wrong reason | `app.admin_token(email, false, &[key])` creates a non-system actor (checklist C) |
| Scope check returns 403 | Leaks that the id exists | Return `NotFound` |
| Serde key and `key()` differ | Token permissions do not match | Registry test catches it |
| Permission checked in the service only | Hard to see in review; inconsistent | Permission in the handler, scope in the service |
