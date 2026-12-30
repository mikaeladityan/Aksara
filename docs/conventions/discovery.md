# Discovery

Every design or plan starts from the real codebase and from known practice, not from memory or
guesses. This file owns the discovery step. `feature-discovery` step 2, `feature-design` step 1,
`feature-plan` step 1, and `.agents/prompt-brainstorming.md` link here. `bug-fix` §4 uses the
same tools to trace a cause.

## When

| Job | Discovery |
|---|---|
| Standard and Full (`feature-discovery`) | All of it, before the first question round |
| Standard and Full (`feature-design`, `feature-plan`) | Codebase only, for the design choices; the research is done |
| Bug tier (`bug-fix` §4) | Codebase only, along the failing path |
| Fast tier, `chore`, `docs` | The files you edit; one line of findings in the plan mini's `## Design` |

## 1. Codebase

Answer these with evidence (`path:line`) before you ask the user anything:

1. What exists for this domain now: modules, tables, migrations, endpoints, screens, jobs.
2. Which shared primitives the change can reuse instead of writing new code:
   - backend: `crates/platform/src/` (auth, audit, outbox, idempotency, pagination, money,
     extract, retention, schedules);
   - frontend: `packages/web-core`, `packages/ui`, and the app's `src/lib/`.
3. Which permission keys, error codes, and DTOs exist that the change must follow.
4. Which other modules call the code you will change (blast radius).
5. What is missing: write "not found" for each item you searched for and did not find.

Tools, in this order:

| Tool | When | Command |
|---|---|---|
| CodeGraph MCP | The `codegraph` MCP server is connected (Claude Code: `claude mcp list`) | `codegraph_explore` for "how does X work"; `codegraph_callers`, `codegraph_impact` before you change a symbol |
| CodeGraph CLI | Any agent, when `.codegraph/` exists | `codegraph query <name>`, `codegraph callers <symbol>`, `codegraph impact <symbol>`, `codegraph affected <files>` |
| Text search | No index, or to confirm a hit | `rg`, `git ls-files` |

The index is local and gitignored. Create or refresh it from the repo root:
`codegraph init` (first time) or `codegraph sync` (after a pull or a branch switch).
Each worktree has its own index; run `codegraph init` there before you query it.

Permissions: `.claude/settings.json` allows the read commands and `init` / `sync`. The worker
allowlist in `orchestrator/references/transports.md` matches it. If a command is denied, use
text search and say so in the findings. Do not widen a permission to get past it.

Read-only reviewers (Claude with `Read,Grep,Glob`, AGY in plan mode) have no shell. They check
reuse with Grep and Read, against the findings the author wrote.

## 2. Research

Research is required in `feature-discovery`, and in any job that adds a business rule, a
workflow, or a new library. Find known practice first:

- the business norm (for example Tenant appointment rules, invoice numbering, quota FIFO);
- the law and regulation that apply (for example personal and health data, tax invoices);
- the official docs of the library at the version in `AGENTS.md` → Stack;
- a known failure or abuse case for this kind of feature.

Use the source order in `feature-discovery/references/sources.md`. Every default that a
question proposes has a source, or the question marks it `[Guessing]`.

A schema or code from another repo is evidence, not a spec. Test each element against the
feature, keep only what it needs, and record each decision (`backend-database/references/schema-design.md` §7).

Run a code example at the installed versions before you write it into a skill or a rule (L002). A scratch folder is enough.

Use a web search tool when one is available. Cite each source (title and URL) in the findings.
Mark a claim without a source `[Guessing]`. A source never overrides `docs/product-context.md`
or a user decision: list the conflict as a question instead.

## 3. Memory

Agent memory (Claude auto-memory, `.remember/`) is private to one agent and one machine. Other
agents cannot read it.

- Read it as a hint only. Check every hint against the repo before you rely on it.
- A decision that still holds and is not in the repo goes into the repo docs in the same change:
  `docs/product-context.md`, an ADR in `docs/architecture/`, or the module docs.
- Never make a skill step depend on memory.

## 4. Shared code and identity

Reuse has one limit: code that knows the identity stays in its app (ADR 0005). This holds even
when two apps have the same lines. Identity code is auth, session, actor, permissions,
navigation, the app shell, and routes. Only identity-free code moves to `packages/ui` or
`packages/web-core`.

## 5. Output: "Codebase findings"

Write the findings once, where the reviewer will see them:

- Standard and Full: the `## Codebase findings` section of `docs/modules/<module>/README.md`
  (`feature-discovery` step 2).
- A change without a module folder (a platform change): the `## Discovery` section of the plan.
- Fast, `chore`, `docs`: one line in the plan mini's `## Design`.

Format:

```markdown
## Codebase findings

- Exists: <thing> (`path:line`)
- Reuse: <primitive> for <need> (`path:line`)
- Affected: <module or symbol> calls <changed symbol> (`path:line`)
- Not found: <thing searched for>
- Practice: <norm or library guidance> (<source title>, <URL>)
- Recommendation: <the approach you propose and why, one line each>
```

The DESIGN and PLAN reviewers check this section (`.agents/prompt-review.md`). A design that adds
code the findings show already exists is a finding.
