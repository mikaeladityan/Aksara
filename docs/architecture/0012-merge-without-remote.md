# 0012 Merging without a remote

Status: Accepted 2026-12-30

## Context

The repository has no remote yet. The rules for pull requests and CI cannot run.

## Decision

- Without a remote: run the full gate on the branch, show the user the result, and merge into the local
  `main` only after the user approves.
- With a remote: the pull request path with `ci-ok` applies from the first push.
- `POLICY.md` owns both paths. `branch-finish` and `github-tracking` follow it.

## Consequences

- `.github/workflows/ci.yml` exists but has never run. Its first run is part of the first push.

## Revisit when

- The first remote exists. Remove the local path after the team uses pull requests only.
