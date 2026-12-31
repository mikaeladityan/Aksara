# L008 — A revocation time from now() was older than the row that it ended

Date: 2026-12-31 · Area: backend · Source: review · Status: active
Keywords: postgres, now, clock_timestamp, lock, race, session

## Symptom

A password reset answered 500 when a sign-in committed while the reset waited for the account row.

## Cause

`now()` is the start of the transaction. After the wait, `revoked_at` was older than `created_at` of the new session, and a CHECK refused the row.

## Rule

After a wait for a row lock, write a time with clock_timestamp(), never with now().

## Guard

Rule D07 in `.agents/skills/backend-dev-flow/references/rules.md` cites L008. A test in `portal_links.rs` holds the lock during a sign-in.

## Evidence

Commit `15e2803`. The Admin revoke statements are fixed too; tests in `admin_session.rs` hold the lock during a sign-in.
