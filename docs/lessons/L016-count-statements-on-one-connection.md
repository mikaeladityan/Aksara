# L016 — A statement count test was flaky through a new connection

Date: 2027-01-01 · Area: test · Source: execution · Status: active
Keywords: count_queries, t09, flaky, pool, connection, last_seen_at

## Symptom

A test compares the statements of a route for 1 and for 20 rows. It failed now and then with one statement more.

## Cause

The pool opened a new connection inside the counted request, and its set-up statement counted. Also, a session older than a minute wrote `last_seen_at` in one of the two runs.

## Rule

Run a statement count test through the router on one connection, with a session whose last_seen_at is fresh.

## Guard

`count_statements` in `apps/core-api/tests/it/common/` refuses an app with more than one connection. `refresh_sessions` renews the sessions. `.agents/skills/backend-testing/references/integrity.md` → Statement count cites L016.

## Evidence

Track be of `docs/plans/2026-12-31-lembaga.md`, the fixes `8fdb1d9` and `78cbb80`.

It came back on 2027-01-01 and turned `main` red (CI run 53046589353). The first fix changed two of four test files, and nobody searched for the other two.
