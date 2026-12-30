---
name: design-board
description: 'Render one offline HTML page to compare design options (Mermaid diagrams, wireframes), the module docs, and the plan task graph. Use for every tier once the plan exists (plan mini included), when a design question has a visual trade-off, before the start bundle, or for "tunjukkan diagramnya", "wireframe", "buka board".'
---

# Design Board

A viewer, not a document. The source of truth stays in `docs/modules/<module>/` and
`docs/plans/`. The board renders them, plus an optional set of option cards, into one HTML file
that the user opens in a browser. The user answers in the terminal.

**Why:** `feature-discovery` and `feature-design` ask at most 4 questions per round. A question
with a visual trade-off (screen flow, state machine, ERD, screen layout) is hard to judge as text. One card
per option with a small diagram makes the choice clear without more questions.

## Render

Run from the repo root. Every input is optional, but pass at least one of the first four.

| Flag | Input |
|---|---|
| `--board <file.json>` | Option cards (`references/board-schema.md`) |
| `--module <docs/modules/<module>>` | Module docs folder; must exist (Standard tier before its docs: omit it) |
| `--doc <file.md>` | One extra Markdown doc, for example an ADR in `docs/architecture/`; repeat the flag for more |
| `--plan <docs/plans/<file>.md>` | Plan; the task graph comes from its `Depends` column |
| `--uat <docs/uat/<file>.md>` | UAT report; each PNG it links (inside `docs/uat/`) renders in an evidence gallery |
| `--open` | Open the page in the default browser |
| `--out <file.html>` | Output path inside `.design-board/` at the repo root; default `<topic>.html` there |

```bash
bun .agents/skills/design-board/scripts/render-board.ts \
  --board .design-board/<topic>.json \
  --module docs/modules/<module> \
  --plan docs/plans/<date>-<topic>.md \
  --open
```

The output is gitignored and about 5.5 MB because Mermaid is inlined.

## When to use it

| Moment | Inputs | Who looks |
|---|---|---|
| `feature-discovery` step 6 or `feature-design` step 2: a question has 2–3 options with a diagram | `--board` | user, before answering |
| `feature-design` step 3: the screen flow and the elements of `ui.md` | `--module` | user, before `api.md` |
| `feature-plan` step 7: the start bundle (Standard, Full) | `--module --plan`, plus `--doc` for each linked ADR | user, doc reviewer |
| `feature-plan` plan mini step 5 (Fast, Bug) | `--plan` | user, at the Plan stop |
| `frontend-ui` before a new screen: compare layouts | `--board` with `wireframe` cards, or `--module` | user |
| UAT evidence check and 7c sign-off (`docs/testing/browser-ui.md` → Evidence) | `--uat` | builder, user |

Every tier renders its plan. Skip only the `--board` option cards when every question has a
plain yes/no answer.

## Option cards (`--board`)

Write `.design-board/<topic>.json`. Schema and a full example: `references/board-schema.md`,
`assets/examples/board.example.json`. Rules:

1. One card per option, 2–3 options per question, one `default` per question.
   Write the board text (questions, titles, summaries, trade-off keys) in Indonesian: it is
   addressed to the user, like the chat batch. Module docs and plans stay in English. Apply the
   writing standard (`docs/conventions/writing-standard.md`): one idea per sentence, at most
   20 words, the domain terms of `docs/product-context.md`, no filler. State the trade-off,
   not praise for an option.
2. A card has one of `mermaid` (ERD, state, sequence, flowchart) or `wireframe`. Keep diagrams
   under 12 nodes. The card shows a difference, not the whole model.
3. `tradeoff` has the same keys on every card of a question (for example Cost, Risk,
   Reversible).
4. Each question carries the rule IDs it decides (`D11`, `FD04`, ...).
5. The board file is temporary. After the user answers, write the chosen option into the module
   docs as usual. Never link to the board from a doc.

The page ends with a reply line, for example `Q1=A Q2=B Q3=default`. Ask the user to reply in
that form.

## Wireframes in `ui.md`

A screen in `ui.md` may carry one `wireframe` fenced block. The board renders it as boxes with
the `docs/DESIGN.md` tokens. Syntax: `references/wireframe.md`. Keep wireframes to layout and
labels: rows, boxes, which button is primary. No colors, no pixel sizes. The data names, actions,
and permissions of the screen go in its `Elements` table under the wireframe. The frontend
skills build the real screen.

## Rules

- The board never replaces the question message of `feature-discovery` or `feature-design`. It
  illustrates the round.
- Do not commit `.design-board/`. Commit module docs, plan, and `ui.md` wireframes only.
- Do not edit `assets/vendor/`. Versions: `assets/vendor/VERSIONS.txt`. To upgrade, download
  the new `mermaid.min.js`, `marked.umd.js`, and `purify.min.js`, update the file, re-render
  the example, and check that every diagram type in the example still renders.
- Mermaid runs with `securityLevel: "strict"`. DOMPurify is the XSS defense: Markdown HTML
  goes through it (no scripts, event handlers, images, or external URLs). The
  Content-Security-Policy meta tag is a second layer that blocks network loads and so limits
  exfiltration; it allows inline script for the vendored libraries, so it does not stop
  injection on its own. Keep both when you edit `assets/board.html`.

## Check before you show it

- [ ] Every question in the board JSON is also in the chat message (the board is a mirror).
- [ ] Every card has a diagram or a wireframe, or a `tradeoff` table at minimum.
- [ ] The rendered page opens and no diagram shows `Syntax error`. Check it in a headless
      browser before you report the board; an exit 0 of the script is not proof.
- [ ] `render-board.ts` exits 1 on a plan `Depends` token that is not a task id.
- [ ] The render ran after the last edit of every input file.
- [ ] `render-board.ts` exits 1 on a `;` or `#` in a sequence message. Check other
      Mermaid errors on the page.
