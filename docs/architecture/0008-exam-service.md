# 0008 A separate exam service

Status: Accepted 2026-12-30 (owner). Built with the exam design.

## Context

The exam part will change most often and carries the peak load: many participants start at the same
minute. A failure there must not stop the Portal, and a Portal release must not touch a running exam.

## Decision

- `apps/exam-api` is its own service with its own PostgreSQL database, in this monorepo. It uses `crates/platform`.
- `core-api` publishes a locked, versioned exam package: questions and participants, never the answer key.
- During an exam, `exam-api` does not call `core-api`. Final answers and events return through the outbox.
  `core-api` scores them.
- An answer counts as saved only after the commit in PostgreSQL. A resend is idempotent. The server owns the time.
- No Kafka and no further split without a measured need.

## Consequences

- Two databases need two migration sets and two backups. No query joins across them.
- The package version and the returned answers need a contract of their own.

## Revisit when

- A load test shows that one PostgreSQL primary cannot take the answer writes of the largest sold event.
