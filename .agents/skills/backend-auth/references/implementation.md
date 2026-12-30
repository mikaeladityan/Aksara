# Auth Implementation

The real files are the source of truth. This page says where each part lives and why.

| File | Owns |
|---|---|
| `crates/platform/src/auth/actor.rs` | `Actor<P>`: the caller, generic over the permission enum. `require`, `has`, `user_id` |
| `crates/platform/src/auth/token.rs` | `TokenCodec`: PASETO `v4.local` with `sid`, `iat`, `exp`. The audience is the implicit assertion |
| `crates/platform/src/auth/password.rs` | Argon2id hash and verify, a process-wide slot limit, and a dummy verify |
| `apps/core-api/src/permission.rs` | The `Permission` enum and `type Actor = platform::auth::Actor<Permission>` |
| `apps/core-api/src/modules/admin/auth/authenticate.rs` | `authenticate_admin` middleware and `AdminSession` |
| `apps/core-api/src/modules/admin/accounts/service.rs` | Division, Position, Role, key set, and Account rules |

`crates/platform` knows no business permission. A module imports the alias:
`use crate::permission::{Actor, Permission};`.

## The registry

- One variant per key, `<module>:<action>`, in `#[serde(rename)]`, `key()`, and the list of its
  identity (`Permission::ADMIN`). A Portal key goes into its own list, never into `ADMIN`.
- `admin_from_key` returns `None` for an unknown key, so a stored key of a removed permission still
  loads. The write path refuses an unknown key.
- `references()` names the choices of other modules that a key opens (planned, `rbac`).
- `prerequisite()` names the read key that a write key needs. A Role that holds a write key
  without its read key is refused with 422.

## The middleware and the token

- `authenticate_admin` acts on `/admin` and `/admin/*` only. One query loads the session, the
  `Account`, the Role, and the keys on every request. Nothing is cached, so a revoke or a
  permission change applies at the next request.
- A new identity adds its own middleware on its own route group and audience (S20).
- The permissions are never in the token.

## Rules of account management

- An actor cannot grant a key that they do not hold (S14).
- An actor must hold every key of the target Account to edit, move, suspend, reactivate, unlock, or
  reset it. Otherwise a weaker admin takes over a stronger Account through a password reset.
  Answer: 403 `permission_not_held` with path `account_id`.
- An actor cannot change their own Account through the management endpoints.
- At least one active Super Admin remains. Check it under one lock (D14).
- A suspend, a password reset, and a password change revoke the sessions in the same transaction.
- A new password differs from the current one.
- A hidden Division takes no new Account, and a Division with an Account cannot be hidden. No path changes a system Division, Position, or Role (ADR 0020).
