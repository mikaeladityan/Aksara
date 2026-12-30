# Admin accounts — Flows

## Account lifecycle

```mermaid
stateDiagram-v2
    [*] --> active_reset: create (admin_accounts:write)
    active_reset --> active: own password change
    active --> active_reset: operator reset (admin_accounts:write)
    active --> suspended: suspend (admin_accounts:write)
    active_reset --> suspended: suspend
    suspended --> active_reset: operator reset
    suspended --> active: reactivate (admin_accounts:write)
    active --> active: unlock, edit, Role change
```

`active_reset` is `status = active` with `password_reset_required = true`.

| Transition | Who | Guard | Side effects | Status |
|---|---|---|---|---|
| create → active_reset | `admin_accounts:write` | the Division of the Role is active (BR10); actor may assign it (BR8); email free (BR11) | audit `account_create` (no secret) | implemented |
| active_reset → active | the Account itself | current temporary password right | flag cleared; other sessions revoked (admin-auth BR8) | implemented |
| active → active_reset (reset) | `admin_accounts:write` | not own row (BR5); reason (BR7); BR6 count under the advisory lock; rate limit (BR14) | new hash; lock cleared; every session revoked; audit with reason | implemented |
| active → suspended | `admin_accounts:write` | not own row; reason; BR6 count under the advisory lock | every session revoked; audit before and after | implemented |
| suspended → active | `admin_accounts:write` | reason | audit | implemented |
| unlock | `admin_accounts:write` | not own row; reason | counter and lock cleared; audit | implemented |
| Role change | `admin_accounts:write` | not own row; reason; the Division of the target Role is active; BR8; BR6 count under the advisory lock | audit before and after | implemented |

## Suspend flow

```mermaid
sequenceDiagram
    actor O as Operator
    participant W as apps/admin-web (BFF)
    participant A as apps/core-api
    participant D as Postgres
    O->>W: confirm suspend with a reason
    W->>W: hooks load the actor, action requires admin_accounts:write
    W->>A: POST /admin/accounts/{id}/suspend
    A->>A: actor.require(admin_accounts:write), reject own id (BR5)
    A->>D: begin, take the module advisory lock, lock the Account row FOR UPDATE
    A->>D: count active Super Admins without the target (BR6)
    alt count is zero
        A-->>W: 409 last_super_admin
    else allowed
        A->>D: set status suspended, revoke every session, audit with reason and before and after
        A->>D: commit, the constraint trigger repeats the count (D13)
        A-->>W: 200 account
    end
    W-->>O: toast, detail reloads
```

The next request of the suspended Account is 401 (admin-auth BR10): `authenticate_admin`
loads the status on every request.

## Password reset required

```mermaid
sequenceDiagram
    actor N as New admin
    participant W as apps/admin-web (BFF)
    participant A as apps/core-api
    N->>W: login with the temporary password
    W->>A: POST /admin/auth/login
    A-->>W: 200 token
    W->>A: GET /admin/me
    A-->>W: 200 with password_reset_required true
    W-->>N: redirect to /account with a "change your password" notice
    N->>W: open another route
    W->>A: GET /admin/accounts
    A-->>W: 403 password_change_required
    W-->>N: redirect to /account
    N->>W: change password
    W->>A: POST /admin/me/password
    A-->>W: 204, flag cleared
```

## Jobs and cross-module calls

| Name | Trigger | Idempotency key | Retry | Status |
|---|---|---|---|---|
| none | – | – | – | – |

The module calls admin-auth through its repository for the session revoke and the password
hash (A02). It enqueues no job.
