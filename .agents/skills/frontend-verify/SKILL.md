---
name: frontend-verify
description: 'Required gate before you call frontend work done: api-client regeneration, svelte-check, ESLint and Prettier, Vitest projects, build, canonical greps, bun audit; report results as they came out. Use before "done", "selesai", a push, or a PR, even for a one-line change, and for "CI lolos?". Task work runs the feature tests only.'
---

# Frontend Quality Gate

"Done" is valid only with output from commands run in this session.

## Bounded verification

- While you work: only the tests of the feature (`frontend-testing` → Commands).
- At the end: the full gate below, once, on the final code, in `branch-finish` or O7.
- After a small fix: rerun the steps whose inputs changed. Name the evidence that you reuse.
- Documentation-only or skill-only changes: no build and no app tests. Run the script tests of `POLICY.md`
  item 2a.

## Full gate

Run it from the repo root. Stop at the first failure and fix it.

```bash
# 0. Contract, when openapi.json changed (FD01)
bun turbo run build --filter=@aksara/api-client

# 1. Lint and format: every web app, packages/*, one run from the root
bun run lint:web

# 2. Types, tests, build. One task at a time: two Chromium runs disturb each other.
bun turbo run check test build --filter=!core-api --concurrency=1

# 3. Canonical greps: every web app, packages/ui, packages/web-core
bun .agents/skills/frontend-verify/scripts/verify-greps.ts

# 4. Dependencies, when package.json or bun.lock changed
bun audit

# 5. The example, when templates/app or a frontend library version changed
bun run check:template

# 6. Repo scripts, when a file under scripts/ or a skill's scripts/ changed
bun test scripts ./.agents/skills
```

`bun run format:web` fixes the format and the simple findings. Turbo skips a script that a package does not
have: a new package with code needs `check` and `test`. Lint needs nothing: the root run finds it.

## What each step proves

| Step | Proves |
|---|---|
| `lint:web` (Prettier, then `eslint.config.js`) | FT01 no `any`, FT04 no stores, FT07 no state library, FT08 keyed `{#each}`, FA05 imports, FA06 complete query keys, FD05, FF04, FS03, unused code |
| `check` (`svelte-kit sync`, `svelte-check --fail-on-warnings`) | types, contract drift (FF02, FU07), Svelte a11y warnings |
| `test` | the `server` and `browser` projects |
| `build` | no server module in client code (FA02, FA04) |
| greps | 6a palettes, 6b color literals, 6c native controls, 6d deprecated Query methods, 6e `openapi-fetch` outside server code, 6f tokens in browser storage, 6g radius and px sizes, 6h text below 10px, 6i component outside `components/`, 6j feature import cycle, 6k text opacity, 6l legacy Svelte and removed modules, 6m `{@html}`, 6n error toast, 6o module state |

`--include-ui` also checks `packages/ui/src/components/ui/`; run it after you add a primitive. `--root <dir>`
scans a scratch folder. A grep cannot see a value built at runtime: that stays a review check.

A missing Chromium is a failed step, not a pass. Playwright E2E is not part of this gate; it runs in the
UAT phase (`docs/testing/browser-ui.md`).

## Fixing a failure

| Fails at | Fix |
|---|---|
| `satisfies` in a schema | update the schema to the new DTO; never loosen the type |
| ESLint | the message names the rule ID; never add `eslint-disable`, except for a sanitized `{@html}` with its reason (FS03) |
| `labels.ts` misses a key | add the Indonesian label |
| build: server module in client code | move the call behind `/bff/*` or a form action |
| grep 6a, 6b, 6k | a semantic token; add a new color to `styles.css` first |
| grep 6c | the component of `packages/ui` |
| grep 6j | move the shared part to the feature that both use, or to a package |
| grep 6o | `event.locals`, context, or a class created per request |
| `bun audit` | update the package; when no fix exists, tell the user and record the risk |

Never fix the gate with `@ts-ignore`, `eslint-disable`, `.skip`, `.only`, a removed assertion, or a narrower grep (FT01, FQ05).

## Report

```
Frontend verification:
- contract ⏭️ skipped, openapi.json unchanged
- lint:web ✅   check ✅   test ✅ (38 server, 4 browser)   build ✅
- greps 6a–6p ✅ no hit
- bun audit ⏭️ skipped, no dependency change
```

Copy counts from the real output. A step that failed or could not run goes in the first line.
