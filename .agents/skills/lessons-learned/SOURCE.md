# Source of this skill

| Field | Value |
|---|---|
| Upstream | https://github.com/mikaeladityan/lessons-learned |
| Version, commit | 1.3.0, `db28cf0` |
| Installed | 2026-12-30, a copy of `skills/lessons-learned/` |
| License | MIT (`LICENSE`) |

## Local files and edits

- `SOURCE.md` is local.
- `SKILL.md`: a shorter `description` (the listing budget of `scripts/check-skill-descriptions.ts`).
- The upstream test file (`lessons.test.mjs`) is not here. It adds 11 seconds to each run of the skill tests. It passed
  in this repo on 2026-12-30 (136 tests).

## Setup of this repo

Folder `docs/lessons/`, fold mode `ask`, trigger block in `AGENTS.md` only. `CLAUDE.md` imports that
file and `.gemini/settings.json` lists it. This repo runs scripts with Bun: write `bun` where
the text says `node`.

## Update

1. Clone upstream into `/tmp/<topic>/`. Read the diff of `lessons.mjs`, and run its tests there.
2. Replace the upstream files, repeat the edit above, and keep `SOURCE.md`.
3. Run `bun .agents/skills/lessons-learned/scripts/lessons.mjs init`. It updates `docs/lessons/lessons.mjs`.
