# L012 — A shared target directory made the RED run pass

Date: 2026-12-31 · Area: test · Source: execution · Status: active
Keywords: cargo, target, red, stale, worktree, test

## Symptom

The two new race tests passed 7 of 7 against the old sources. The bug was still there.

## Cause

The scratch worktree of the bug proof built its fixed library into the same `target/`. Cargo compares file times, so it saw no newer source and kept that build [Likely].

## Rule

After a scratch worktree built into the shared target directory, touch the Rust sources before a RED run.

## Guard

`bug-fix` §1 names the `touch` command and cites L012.

## Evidence

`bugfix/admin-session-revoke`, commit `7f62c56`. After the `touch`, the same tests answered 500 on all five actions.
