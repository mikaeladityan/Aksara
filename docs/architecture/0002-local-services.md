# 0002 Local services without Docker

Status: Accepted 2026-12-30

## Context

The developer machine runs PostgreSQL 18 and Redis 8 as Homebrew services, shared with other projects.

## Decision

- Use the host services (`AGENTS.md` → Local setup). Database `aksara_dev`; Redis index 8 for
  development and 9 for tests; API `127.0.0.1:3100`; Admin web port 5184.
- `#[sqlx::test]` creates a temporary database per test from `DATABASE_URL`.
- CI uses service containers, because the runner has no Homebrew services.
- Object storage tests use versitygw on the host.

## Consequences

- The local Redis has no AOF and is shared, so it does not prove J08. Production needs its own queue
  instance with `noeviction` and AOF.
- Check an index with `redis-cli client list` before you take a new one.

## Revisit when

- A second developer cannot reproduce the setup, or a service version must differ per project.
