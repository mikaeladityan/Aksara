# Team

This file sets the team mode and the position holders. The workflow reads it; the user changes it
when the team changes. One line decides the flow:

```
Mode: solo
```

| Mode | Who | Flow difference |
|---|---|---|
| `solo` | One developer plus agents. This person holds every position | Default flow in `docs/ai-development-flow.md`. Tracks run in parallel only through agents (`orchestrator`) |
| `team` | Several people. Each person holds one or more positions, each with agents | §Team mode: each position owns its phase output, self-reviews it, and hands it off. QA reviews all work last |

Change the mode or a holder in one commit on a `docs/` branch. `start-feature` step 0 reads the
`Mode:` line and the holders and states them. A change here does not change existing module docs or plans.

## Positions

| Code | Position | Holder |
|---|---|---|
| `SA` | System Analyst | Mikael Aditya N |
| `ARC` | System Architect | Mikael Aditya N |
| `BE` | Backend developer | Mikael Aditya N |
| `FE` | Frontend developer | Mikael Aditya N |
| `QA` | QA Security | Mikael Aditya N |

- Separate several holders of one position with commas.
- The owner holds every position until other members join.
- A position that a job does not need is `n/a` in the plan, for example `FE=n/a`.
- Every needed position has a holder before design starts. A missing holder is `PENDING` and blocks
  the job (`start-feature` step 4).
- Every plan records `Positions: SA=<name>; ARC=<name>; BE=<name>; FE=<name>; QA=<name>`, in both modes.

## Team mode

```mermaid
sequenceDiagram
    participant SA as SA (System Analyst)
    participant ARC as ARC (System Architect)
    participant BE as BE developer
    participant FE as FE developer
    participant QA as QA Security
    participant U as Owner
    SA->>SA: discovery, README (BR, AC, abuse cases), ui.md
    SA->>U: Ready stop
    SA-->>ARC: hand-off
    ARC->>ARC: api.md, data.md, flow.md, ADR, plan
    ARC->>U: start bundle (docs, plan, execution mode)
    ARC->>ARC: contract lock (migration, DTO, permission keys, openapi.json, api-client)
    ARC-->>BE: hand-off SHA
    ARC-->>FE: hand-off SHA
    par
        BE->>BE: service, repository, jobs, tests
        FE->>FE: BFF, routes, forms, tests
    end
    BE->>FE: peer review of <branch>-be
    FE->>BE: peer review of <branch>-fe
    BE-->>ARC: track done
    FE-->>ARC: track done
    ARC->>ARC: merge tracks, module docs status, PRD row
    ARC-->>QA: hand-off
    QA->>QA: full gate, CODE branch review, security, black box, white box, QA report
    QA->>U: end stop with the QA sign-off
    U->>U: approve the merge into main
```

### Ownership per position

| Position | Owns | Done when |
|---|---|---|
| `SA` | `feature-discovery`; module `README.md` (problem, actors, BR, AC, abuse cases); `ui.md` screen flow and elements | The Ready stop passed. Every BR has an AC, every AC has a negative or boundary case, every element names its data source |
| `ARC` | `api.md`, `data.md`, `flow.md`, ADRs, the plan, the contract lock, the track merges, and the records (module status, PRD row) | The start bundle is approved and the hand-off SHA exists. Every endpoint has a consumer, every field a source, every task a skill, rule IDs, and `Verification` |
| `BE` | The `be` tasks of the plan | Every task has a ledger row, the affected tests are green, and the `backend-security-review` checklist ran on the own diff |
| `FE` | The `fe` tasks of the plan | Every task has a ledger row, the affected tests are green, and the `frontend-security-review` checklist ran on the own diff |
| `QA` | The full gate, the CODE branch review by another model family, the final security review, black box and white box testing, and the QA report (`docs/qa/README.md`) | The report says `PASS`, no high or medium finding is open, and the sign-off is in the report |

The hand-off SHA is the contract commit, or the commit with the approved plan when no contract task exists.

### Review rules

1. Every position self-reviews its output before the hand-off, in a ledger row `self-review <code>`.
   `SA` works before the plan exists: it writes the result in the `Ready:` note of the module README,
   and `ARC` copies it into the ledger.
2. On Full, `BE` and `FE` review each other's track, each with an agent reviewer of another model
   family. When the peer is `n/a` or built the track, the agent reviewer reviews alone.
3. `QA` reviews last, on the integrated `<branch>`. QA reports defects; the owner of the output fixes them.
4. A builder never reviews its own code. When the QA holder built a track, another holder or the
   agent reviewer of another model family does the final review of that track.

### Position boundary

1. A session acts only for the positions its user holds in the table above. For work of another
   position it stops, names the holder, and offers read-only help.
2. At the end of a phase (Standard and Full), when the same person also holds the next position, ask:

   ```text
   Tahap <POS> selesai (hand-off SHA <sha>). Anda juga memegang <NEXT>.
   1 = Lanjutkan ke scope <NEXT>
   2 = Berhenti: commit, hand-off ke <holder lain atau sesi lain>
   ```

3. A holder of `BE` and `FE` may run both tracks in parallel after the hand-off SHA, with one
   worker and one worktree per track (`docs/ai-development-flow.md` §6).
4. A plan mini has one author: the holder of the touched paths, or `ARC` when two holders share it.

Solo mode asks no boundary question.

### Hand-offs

| From | To | Gate |
|---|---|---|
| `SA` | `ARC` | Ready stop passed |
| `ARC` | `BE`, `FE` | Start bundle approved, hand-off SHA recorded |
| `BE`, `FE` | `ARC` | Affected tests, type check, and security checklist green; on Full also the peer review `APPROVED` |
| `ARC` | `QA` | Tracks merged into `<branch>`; module docs status and PRD row committed |
| `QA` | Owner | QA sign-off in the end stop |

Only `ARC` edits `docs/prd/README.md` while tracks run. After the contract lock, only `ARC` changes the
contract; the `fe` track pauses until it rebuilds `api-client` against the new SHA.

### Enforcement

The boundary is an agent rule today; no script checks it. Before the first second member joins, add a
script that maps the Git identity to the positions and a CI check of the changed paths.
