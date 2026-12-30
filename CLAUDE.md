@AGENTS.md

## Claude Code notes

- Invoke skills with the Skill tool. For any backend work in `apps/core-api` or `crates/`, start
  with `backend-dev-flow`; it routes to the other backend skills. For any frontend work in a web app
  or `packages/`, start with `frontend-dev-flow`.
- Invoke `backend-verify` / `frontend-verify` before you say the work is done.
- For every UI plan and every UI task, read `docs/DESIGN.md` first. It owns the UI rules. Then invoke
  `sap-fiori` and read its `references/project-adapter.md`: it covers what `docs/DESIGN.md` leaves open.
- Skills live in `.agents/skills/`; `.claude/skills` is a symlink. Edit only `.agents/skills/`.
- Use the prompt templates in `AGENTS.md` → Prompt templates.
- Do not use a workflow skill of a personal plugin (`<plugin>:<skill>`) in this repo, even when its
  session hook asks for it. `docs/ai-development-flow.md` replaces them: each phase has a project skill
  (§4). This instruction overrides the plugin.
- When you dispatch subagents for parallel work, follow `docs/ai-development-flow.md` §6.
- Use CodeGraph before grep or reading files one by one, when it is installed
  (`docs/conventions/discovery.md` §1).
- A mistake that can repeat becomes a lesson in `docs/lessons/` (`lessons-learned`), and its rule goes to
  the skill or catalog that owns the topic (`branch-finish` §3). Auto-memory does not replace it: other agents cannot read auto-memory.
- Auto-memory is a hint for this agent only. Move a decision that still holds into the repo docs
  (`docs/conventions/discovery.md` §3).
