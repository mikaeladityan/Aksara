# Architecture Decisions

One short record per decision that shapes more than one module: context, decision, consequences, and
revisit triggers. Skills hold the "how"; these records hold the "why". Open decisions stay in
`AGENTS.md` → Open decisions until the user decides them.

| Record | Decision |
|---|---|
| [0001 Stack and repo shape](0001-stack.md) | Rust API, SvelteKit BFFs, one monorepo, contract from Rust to TypeScript |
| [0002 Local services](0002-local-services.md) | Host PostgreSQL and Redis, no Docker |
| [0003 Background jobs](0003-jobs.md) | Redis and apalis; outbox for jobs caused by a database change |
| [0004 Platform primitives](0004-platform-primitives.md) | Request id, logs, health, headers, keyset lists, idempotency |
| [0005 Web apps](0005-web-apps.md) | One web app per identity, shared packages |
| [0006 Module layout](0006-module-layout.md) | Backend modules by identity |
| [0007 Frontend layout and state](0007-frontend-layout-and-state.md) | Feature folders, one owner per kind of state, cache path |
| [0008 Exam service](0008-exam-service.md) | `exam-api` with its own database |
| [0009 UAT phase](0009-uat-phase.md) | Scripted run, exploratory run, sign-off, evidence |
| [0010 Secrets and session time](0010-secrets-and-session-time.md) | Redacted `Debug`, `clock_timestamp()` in the session trim |
| [0011 List query cost](0011-list-query-cost.md) | List read transaction, hybrid search, one index per sort key |
| [0012 Merging without a remote](0012-merge-without-remote.md) | Local merge path and pull request path |
| [0013 Object storage and uploads](0013-object-storage-and-uploads.md) | Private bucket, presigned GET, upload limits |
| [0014 MFA and account recovery](0014-mfa.md) | Mandatory TOTP; another Admin helps, no mail |
| [0015 Portal scopes and roles](0015-portal-scopes-and-roles.md) | One account, global and Lembaga scope, five fixed roles |
| [0016 Participant access](0016-participant-access.md) | Portal ticket, or participant number and PIN; one subdomain per Lembaga |
| [0017 One key covers one task](0017-access-references.md) | References in the registry, options endpoints, keys from the contract |
| [0018 Live updates and stale pages](0018-live-updates.md) | Tab channel, 60-second watch, SSE for job progress and the proctor view |
| [0019 Row level security](0019-row-level-security.md) | Second protection of Tenant data, one restricted database role |
| [0020 Internal organization](0020-internal-organization.md) | Division tree, Position with a rank, Role = Division × Position |
| [0021 Portal sign-in and mail](0021-portal-sign-in-and-mail.md) | Proven email first, sealed mail links, SMTP, Google through the API |
| [0022 Own rows across Tenants](0022-own-rows-across-tenants.md) | A second read-only policy for own memberships and invitations |
