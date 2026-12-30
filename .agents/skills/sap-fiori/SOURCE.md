# Source of this skill

| Field | Value |
|---|---|
| Upstream | https://github.com/kujangga/sap-fiori |
| Version, commit | 4.3.0, `42af986` |
| Installed | 2026-12-30, with the upstream installer and `--core-only` |

`--core-only` means text only: no SAP images and no link to a folder outside the repo.
The media helper (`media.mjs`) is off. For an image, open the SAP page that the article names.

## Local files and edits

- `SOURCE.md` and `references/project-adapter.md` are local. Upstream does not have them.
- `SKILL.md`: a shorter `description` (the listing budget of `scripts/check-skill-descriptions.ts`)
  and one line that points to the adapter.
- Every other file is upstream text. Do not edit it.

## License

The articles under `references/docs/` and `references/mobile/docs/` are SAP text. Upstream has no
license file and asks for permission before redistribution. Before this repo gets a public remote, or
goes to another company, ask the owner to remove those two folders or to get the permission.

On 2026-12-31 the owner of this repo stated that the permission of SAP exists, and chose to keep the two
folders in the public repository. The form of the permission (a letter, a contract, a license) is not
recorded yet: add it here.

## Update

1. Clone upstream into `/tmp/<topic>/`. Read the diff of `scripts/` before you run anything.
2. Install into a second folder with `--core-only`, then compare it with this folder.
3. Replace the upstream files. Keep the local files and repeat the two edits of `SKILL.md`.
4. Run `bun .agents/skills/sap-fiori/scripts/check-refs.mjs --docs` and `bun run check:refs`.
