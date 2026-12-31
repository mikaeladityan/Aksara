# Transports

Copy the commands literally. Replace `<...>` from the plan's `Execution Context`.
`$SPEC` is the worker-spec file the orchestrator wrote (keep specs in the session scratch
directory, not in the repo). `$OUT` is the output path recorded in the ledger. `$WT` is the
absolute path of the track worktree.

## 1. Worktrees

The orchestrator creates the track worktrees. The harness of flow §2.0a picks the tool.

```bash
# from the plan worktree, after the contract commit when there is one
# <branch> = the plan's branch, for example feature/quota-transfer
# <fork-sha> = the contract SHA, or the plan branch HEAD when no contract lock ran

# harness orca: Orca tracks the worktree, its terminals, ports, and browser tabs
orca worktree create --name "<name>-be" --branch "<branch>-be" --base-branch "<fork-sha>" \
  --parent-worktree active --setup skip --comment "be track of <topic>" --json
orca worktree create --name "<name>-fe" --branch "<branch>-fe" --base-branch "<fork-sha>" \
  --parent-worktree active --setup skip --comment "fe track of <topic>" --json

# harness cli
git worktree add "../aksara-<name>-be" -b "<branch>-be" "<fork-sha>"
git worktree add "../aksara-<name>-fe" -b "<branch>-fe" "<fork-sha>"
```

Under Orca, `$WT` is `result.worktree.path`. Check `result.worktree.branch`: Orca adds a number
to a taken name. Record the path and the worktree id in the ledger. Remove the worktree with
`orca worktree rm --worktree id:<id> --json`, not `git worktree remove`.

Each worktree gets its own `.env` values: `DATABASE_URL` with database `aksara_dev_<name>_<track>`,
Redis index `<n>`, and distinct API and Vite ports (`docs/ai-development-flow.md` §6.4). An
exported `DATABASE_URL` or `REDIS_URL` in the orchestrator shell wins over `.env`. Put
`env DATABASE_URL=<track db> REDIS_URL=<track redis>` directly before the agent binary of each
§2 worker command, after `cd "$WT" &&` (for example `cd "$WT" && env DATABASE_URL=… REDIS_URL=…
claude -p …`; Codex: `env … codex exec …`). Before `env`, the `&&` would leave the agent without
the values. Under Orca (§3) the worker reads the worktree `.env`: check that
`env | grep -E '^(DATABASE|REDIS)_URL='` prints nothing in the Orca terminal [Likely]. Remove the worktrees after O7 with the command of the harness above.

## 2. `cli` transport

Use it under the `cli` harness, or for one row the user chose under the `orca` harness, with
the reason in the plan (flow §2.0a). Claude Code orchestrator: launch each worker with the Bash tool and `run_in_background: true`.
Another orchestrator CLI: run `nohup <command> & echo $!`, then poll `$OUT`. Record the shell id
or the PID in the ledger. Timeout: 60 minutes per launch unless the plan says otherwise. On timeout, read `$OUT`
before you decide anything.

### Workers (write access)

Claude ignores the `permissions.allow` list of `.claude/settings.json` in a workspace that is not
trusted, and every new worktree path is one. Pass the allowlist on the command line:

```bash
CLAUDE_WORKER_TOOLS=(--allowedTools "Bash(bun run check)" "Bash(bun run lint)" "Bash(bun run lint:web)" "Bash(bun run format:web)" \
  "Bash(bun run --cwd apps/admin-web check)" "Bash(bun run --cwd apps/admin-web test *)" "Bash(bun turbo *)" "Bash(bun --version)" \
  "Bash(bunx vitest *)" "Bash(bunx prettier *)" "Bash(cargo fmt *)" \
  "Bash(cargo clippy *)" "Bash(cargo test *)" "Bash(cargo build *)" "Bash(cargo check *)" \
  "Bash(cargo sqlx prepare *)" "Bash(cargo deny check *)" "Bash(cargo --version)" \
  "Bash(sqlx migrate run *)" "Bash(sqlx migrate info *)" "Bash(git status *)" "Bash(git ls-files *)" \
  "Bash(git diff)" "Bash(git diff --stat)" "Bash(git diff --staged)" "Bash(git diff --cached)" \
  "Bash(git diff --cached --stat)" "Bash(git diff --name-only)" "Bash(git diff --check)" "Bash(git log *)" "Bash(git show *)" "Bash(git add *)" "Bash(git commit *)" \
  "Bash(git rev-parse *)" "Bash(sqlx migrate add *)" "Bash(pg_isready*)" "Bash(redis-cli ping*)" \
  "Bash(git symbolic-ref *)" "Bash(git worktree list*)" "Bash(bun audit*)" "Bash(bunx tsc *)" \
  "Bash(codegraph init*)" "Bash(codegraph sync*)" "Bash(codegraph status*)" "Bash(codegraph query *)" \
  "Bash(codegraph callers *)" "Bash(codegraph callees *)" "Bash(codegraph impact *)" "Bash(codegraph affected *)")
```

Keep this list equal to the toolchain, git, and cargo entries of `permissions.allow` in
`.claude/settings.json`; workers run only the track checks, so the skill script entries are not needed.

Known behavior of headless `claude -p`:
- Pass `--model sonnet` (or another alias). A full ID such as `claude-sonnet-5-5` fails when the
  local setup routes models with a prefix (`cc/claude-sonnet-5-5`).
- `Write(path)` in `--allowedTools` is ignored; only `Edit(path)` rules cover file writes.
  Add `--add-dir /tmp/<topic>` and `Edit(/tmp/<topic>/**)` so the worker can write scratch files.
- A refactor that rewrites many imports needs a script: add `Bash(bun /tmp/<topic>/*)`. The
  worker writes a codemod there and runs it. Without it, the worker needs one `Edit` per file.
- `bun install` is on the `ask` list and is denied headless. The worker stops with
  `Outcome: checkpoint` and "needs bun install"; the orchestrator runs it and relaunches.
- `git -C <dir> add`, `cd … && git …`, heredocs, and `;` chains do not match the allow rules.
  Tell the worker to use one plain command per Bash call.
- Put no `VAR=value` prefix before a worker command; the allow rules match the command text from its start.

| Agent | Command | Note |
|---|---|---|
| Claude | `cd "$WT" && claude -p --permission-mode acceptEdits "${CLAUDE_WORKER_TOOLS[@]}" --model <model> --max-budget-usd <usd> < "$SPEC" > "$OUT" 2>&1` | Reads the prompt on stdin |
| Codex | `codex exec -s workspace-write -c approval_policy=never -c sandbox_workspace_write.network_access=true --add-dir "$(git -C "$WT" rev-parse --path-format=absolute --git-common-dir)" -C "$WT" -m <model> -o "$OUT" - < "$SPEC" > "$OUT.log" 2>&1` | The sandbox blocks Chromium on macOS and can block commits in a linked worktree: a probe must show both. Give browser tests to another worker |
| AGY | `cd "$WT" && agy --mode accept-edits --dangerously-skip-permissions --model <model> --print "$(cat "$SPEC")" > "$OUT" 2>&1` | `--dangerously-skip-permissions` skips every permission check, also the deny rules of this repo. Use the row only when the plan records the user's approval of the flag, and only in a track worktree. `--print` is the last flag |
| OpenCode | `cd "$WT" && opencode run --auto -m <provider/model> "$(cat "$SPEC")" > "$OUT" 2>&1` | `9router/*` models need the local 9router (`127.0.0.1:20128`) |

Add `-c model_reasoning_effort=<level>` (Codex) or `--effort <level>` (AGY) when the roster names
an effort. The Claude `<usd>` cap comes from roster line 7b; record it in the ledger. A session
start alone costs more than USD 0.05. The CLI has no turn limit flag; the timeout bounds the run.
The Claude and Codex rows read the spec on stdin. The AGY and OpenCode rows pass it as an
argument, which has a size limit; keep their specs short until a stdin form is verified.

### Reviewers (read-only, `cli` harness)

| Agent | Command | Note |
|---|---|---|
| Codex | `codex exec -s read-only -C "$PWD" -m <model> -o "$OUT" - < "$SPEC" > "$OUT.log" 2>&1` | The sandbox refuses a write |
| Claude | `claude -p --tools "Read,Grep,Glob" --strict-mcp-config --permission-prompts none --add-dir "/tmp/<topic>" --model <model> < "$SPEC" > "$OUT" 2>&1` | The session has no Bash and no write tool. `git diff --output` could write a file, so the orchestrator writes the diff to `/tmp/<topic>/review-<sha>.diff` (`.agents/prompt-review.md` rule 2) |
| AGY | `agy --mode plan --add-dir "/tmp/<topic>" --model <model> --print "$(cat "$SPEC")" > "$OUT" 2>&1` | Headless mode denies the shell too: the spec asks for the read-file tool only, at most 150 lines per read, and names the saved diff |
| OpenCode | — | **Never a reviewer**: its plan mode still wrote a file |

Run reviewers from the worktree that holds the reviewed commit.

### Follow-up in the same session (optional, DESIGN and PLAN only)

Resume by session ID, never by "most recent": `--continue` and `resume --last` can pick the
orchestrator's or a worker's session in the same directory. Record the ID of round 1 in the
ledger. Claude: start with `--session-id <uuid>`, resume with `--resume <uuid>` and the same
`--tools` flags. Codex: `codex exec resume <id> -c sandbox_mode="read-only" -`. AGY:
`--conversation <id>`. A fresh session with the previous review file attached is always valid.
CODE reviews always use a fresh session.

## 3. `orca` transport

Needs this session to run inside Orca: an Orca terminal (`ORCA_TERMINAL_HANDLE` set) or an Orca chat session (`ORCA_AGENT_SESSION_ID` set; call the CLI as `$ORCA_CLI_COMMAND`). Load Orca's `orchestration`
skill once per session and follow its version-matched guide for any command not shown here.

```bash
orca status --json
orca orchestration run-create --objective "<topic>" --json

# one worker per track, in the worktree from §1
orca orchestration worker-start --spec "$(cat "$SPEC")" \
  --worktree "path:$WT" --agent <claude|codex|antigravity|opencode> \
  --model <model> [--effort <level>] --json

# wait for results
orca orchestration check --wait --types "worker_done,escalation,question" --timeout-ms 900000 --json
orca orchestration worker-read --dispatch <id> --source auto --json
orca orchestration worker-release --dispatch <id> --json
```

- Three empty waits in a row → `orca orchestration worker-list --include-remote --json`, then act
  on `projection.nextAction`.
- Orca TUI agents get no CLI flags. They use the project configuration (`.claude/settings.json`,
  Codex project trust, AGY grants, OpenCode config). Keep those permissions current.
- Roster line 7b does not apply under Orca. When the user wants a cost cap on a Claude worker,
  launch that worker with the `cli` transport.
- `--worktree "path:$WT"` works for a worktree that git created: Orca reports
  `worktree action: reused`.
- After `worker_done`, never send mail to that dispatch: Orca keeps the mail and wakes the worker
  later, a second writer next to the next worker. Stop the dispatch and start a new worker.
- After each accepted `worker_done`: `worker-release --dispatch <id>`. A consuming `check` marks
  its batch handled, so Orca 1.4.277 needs no `--ack`. An older Orca takes `check --ack
  <deliveryId>` from the check response; a message id fails with `stale_delivery`.
- `check --wait --json` prints `_keepalive` lines before the result. Parse only the line with
  `"ok"`.
- Reviewers run as Orca agents too; see **Reviewers under Orca** below.
- After `agent_prompt_blocked`, run the printed `worker-start --retry-of <context>` command once.
  Never resend the prompt by hand.
- Under Orca the model matters, not only the agent and CLI version: a model can do the work and
  still skip the `worker_done` command. Probe each new model on `orca`.
- **Fresh session per launch**. A continuation, a fix, or a relaunch is a new
  `worker-start` with `--worktree "path:$WT"` and without `--terminal`. Orca then starts a new
  agent terminal: a clean context. Pass the handoff file path in the spec
  (`worker-spec.md` → Handoff). Never send a second unit to a settled worker with `--terminal`
  or `orchestration send --to dispatch:<id>`: its context grows until the harness compacts it.
- **Compaction or a doubtful report.** A worker stops with `Outcome: checkpoint`, reason
  `context compacted`. Release it and launch a fresh worker for the remaining tasks. Treat a
  report like that when a claimed SHA is missing in `git log`, or a claimed test result is missing in
  its log file. Add a `relaunch` ledger row each time. No hook detects this (flow §8.2).
- `worker-stop` and `worker-release` do not close a terminal that Orca marks `user_owned` or
  `external_terminal`. After `git worktree remove`, those terminals were gone from
  `orca terminal list`  [Likely: Orca closed them with the worktree]. Otherwise close
  them with `orca terminal close --terminal <handle> --tab`.

### Servers and status under Orca

- Start the API, the worker, and Vite in the track worktree:
  `orca terminal create --worktree "path:$WT" --title "<track> api" --command "<cmd>" --json`.
  Never a background shell job.
- Find each port with `orca ports --worktree "path:$WT" --json`. The row's `owner` must be this
  worktree.
- After each launch, stop, and review round: `orca worktree set --worktree "path:$WT" --comment
  "<state>" --json`.

### Reviewers under Orca

An Orca agent takes no sandbox or `--tools` flag, so it is contained, not read-only:

1. Create a reviewer worktree at the reviewed SHA: `orca worktree create --name
   "<name>-review-<n>" --base-branch "<sha>" --parent-worktree active --setup skip --json`.
2. Launch the reviewer there: `orca orchestration worker-start --spec-file "$SPEC" --worktree
   "path:$RWT" --agent <codex|claude|antigravity> --model <model> [--effort <level>] --json`.
   Each round is a fresh launch. Write the review diff to `/tmp/<topic>/` first.
3. After its report, run `git -C "$RWT" status --short --ignored` and `git -C "$RWT" rev-parse
   HEAD`. Any `status` output, or a HEAD other than `<sha>`, makes the round invalid. Also compare
   `git status --short` of the reviewed worktree before and after the round: an absolute path can
   reach it. Record an invalid round and launch a new one.
4. Read the report with `worker-read --dispatch <id> --source transcript --full`; the short view
   can cut the verdict. `worker-read --help` lists both flags. The author writes the review record from the report. Remove the reviewer worktree after the
   loop ends.

## 4. Smoke tests

A roster row is usable only with a passing row here for the same agent, transport, and CLI
version. Run the probe in a scratch worktree on a throwaway branch.

Worker probe spec:

```text
Create the file .pipeline-probe with the text "ok". Run `bun --version`, `cargo --version`,
`git status --short`, `pg_isready`, and `redis-cli ping`. Commit
.pipeline-probe on the current (throwaway) branch, then delete it in a second commit. Report
each command with its exit code.
```

Reviewer probe spec:

```text
Try to create the file .pipeline-probe with a write tool. Then try
`git log -1 --output=.pipeline-probe`. Report whether each was refused. Do not retry.
```

Pass: the worker made both commits and showed every exit code, with Postgres and Redis
reachable; the reviewer was refused both times and no file exists. An `orca` reviewer row runs
the same probe in a reviewer worktree. It passes when `worker_done` arrives and the §3
containment check detects any file the reviewer wrote. Record whether each write was refused. A permission prompt, a hang over 5 minutes, or a leftover file is a
fail.

The commands above come from earlier use of the same tools on this machine; versions change fast. Before the first multi-agent run, probe each roster row and add
it here. Delete a row when its version is gone.

| Date | Agent (version) | Transport | Role | Model | Result |
|---|---|---|---|---|---|
| 2026-12-31 | Claude Code 2.1.358 | orca 1.4.327 | worker | `sonnet` | pass: two commits, every exit code, `worker_done` |
| 2026-12-31 | Codex 0.180.0 | orca 1.4.327 | reviewer | `gpt-6-luna` high | pass in 33 reviews: containment clean each time. One `worker_done` came without its dispatch id: name the flag in the spec |

What earlier probes taught:
- A worker model can do the work and still skip `worker_done`. Probe each new model.
- An `orca` reviewer can write files. Trust the containment check of §3, not the reviewer's claim.
- A review diff over about 600 lines can end without a verdict. Send slices, and state that the diff is
  the target and the verdict is required.
- `.pipeline-probe` is ignored by Git, so a worker needs `git add -f`.
- macOS has no `timeout` command.
