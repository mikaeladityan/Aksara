# Plan mini: clean the repository for its first remote

Date: 2026-12-31 · Branch: `chore/public-remote` · Job type: chore · Tier: Fast

## Brief

The owner used a workflow plugin once, to set this repository up. Its two documents, its work folder, and each mention of it go away before the first push. The
project skills own every phase.

## Design

- The two setup documents and the work folder of the plugin are deleted, file by file. Each decision that still holds is in the product context, the ADRs, `docs/DESIGN.md`, and the PRD already.
- The agent documents say "a personal workflow plugin" and name none. The line in `.claude/settings.json` that turns the plugin off stays (owner).
- `check:workflow` keeps two guards without a name: the settings turn every listed plugin off, and no required skill comes from a plugin.
- GitHub gets one commit on top of its own first commit. The full history stays on this machine in the branch `archive/history-2026-12-31`.

## Tasks

| # | Task | Verification |
|---|---|---|
| T1 | Delete the documents and the mentions; change the guard, test first | `bun test scripts`, `bun run check:workflow`, `bun run check:refs`; a search for the name of the plugin finds the settings line only |
| T2 | Merge into `feature/foundation`, then `main`; make the push branch | the tree of the push branch equals the tree of `main` |
| T3 | Push | the owner says yes once more, and the visibility and the SAP articles agree |

## Record

- Approved: 2026-12-31, user. Main executor: Claude Code, this session. One clean commit; the settings line stays
- SAP articles: stay in the public repository. The owner states that the permission of SAP exists (2026-12-31, user); its form is not recorded yet
