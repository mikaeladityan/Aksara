# 0015 One Portal account, two scopes, fixed roles

Status: Accepted 2026-12-30 (owner). Not implemented yet.

## Context

One person can register for an exam, teach in a school, and own a tutoring center. Two accounts for one
person would split the history and double the passwords. A Lembaga is a small customer: it should not have to
learn how to build permissions.

## Decision

- One Portal account per person. The global scope needs only the account. The Lembaga scope needs a
  membership.
- The session holds the active Lembaga. A Tenant-owned query takes it from the session, never from the
  request (S09). A switch clears the query cache (FD05).
- A membership holds one or more fixed roles: Pemilik, Admin Lembaga, Operator, Pengajar, Pengawas. The code
  maps a role to permission keys. The API checks the key, never the role name, so custom roles can come
  later without a change of the endpoints.
- "Admin Lembaga" is a Portal role. It has nothing to do with an Internal Admin of `/admin/*` or with an
  Internal Admin `Role` (ADR 0020). In code a Portal role is a `PortalRole`.
- Anyone creates a Lembaga. An event has an approval state; the publish checks it on the server.
- An event stores its payment mode (`free`, `manual`, `aksara`). Only `free` and `manual` are accepted until
  the gateway has its own design.

## Consequences

- The role table is small and lives in code. A new role is a release.
- The Aksara team gets work: an approval queue in Aksara Admin.

## Revisit when

- Two paying customers ask for the same split that the five roles cannot express.
