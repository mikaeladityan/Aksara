# CI Workflow

`.github/workflows/ci.yml` is the only source of the pipeline. This page explains its decisions.
**State on 2026-12-30: the repository has no remote, so the workflow never ran.** Its first run needs a
check of every action version and step.

| Job | Runs | When |
|---|---|---|
| `changes` | path filters | every push to `main` and every pull request that is not a draft |
| `backend` | fmt, clippy, migrations, `.sqlx` check, tests, `cargo deny`, script tests, rule check, migration check, contract check | a backend or unknown path changed |
| `frontend` | script tests, `lint:web`, `check`, `test` (both Vitest projects), `build`, greps, the frontend example, `bun audit` | a frontend, contract, or unknown path changed |
| `ci-ok` | fails when a needed job did not pass | always; the one required check |

## Rules

- A change of only docs, skills, or agent config starts no run. `POLICY.md` item 2a replaces it. Keep the
  `paths-ignore` lists equal to the docs part of the filters.
- The filters are denylists: an unknown path runs both jobs.
- Tests use a real Postgres and a real Redis from service containers. Never skip them (T05).
- Compile with `SQLX_OFFLINE=true`. A stale `.sqlx/` fails the build.
- The role `aksara_app` exists before any test database is migrated (S17).
- The backend job regenerates `openapi.json` and compares it, once the file exists. The frontend job builds
  from the committed file and needs no Rust.
- The environment holds CI-only values. `scripts/check-ci-env.test.ts` fails when a required key of
  `apps/core-api/src/config.rs` is missing. A real secret never goes into the file.
- `permissions` stays read-only. Pin each action to a full commit SHA before the first run on a remote: a tag can move. Add a weekly run of
  `cargo deny check` and `bun audit` then.
- The object storage tests need an S3 server. The plan that builds ADR 0013 adds it to the backend job.
- There is no release or deploy job. Deployment has no plan yet.
- k6 is not part of CI. Tier 2 never runs on a shared runner (T12).

## Before you change the workflow

1. Run `bun test scripts`: `scripts/ci-workflow.test.ts` checks the shape of the file.
2. Run each changed command locally first.
3. After a remote exists, open the change as its own pull request and read the run to the end.
