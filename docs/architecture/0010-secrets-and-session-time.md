# 0010 Secrets in Debug output and session time

Status: Accepted 2026-12-30

## Context

A DTO that carries a password or a token can reach a log through `{:?}`. A long transaction that
trims sessions can write a time that is already old, because `now()` returns the start of the transaction.

## Decision

- A DTO that holds a password or a token uses `platform::redacted_debug!`. Its `Debug` output is
  `Name { *** }` and shows no field (S03).
- The session trim reads `clock_timestamp()`, so it stamps the time at which it runs (D07).
- A daily schedule deletes a session 30 days after its end. The audit log keeps the history.

## Consequences

- A test prints each such DTO with `{:?}` and expects no value.
- A new time comparison inside a long transaction chooses between `now()` and `clock_timestamp()` on purpose.

## Revisit when

- A secret type from `secrecy` covers every request DTO.
