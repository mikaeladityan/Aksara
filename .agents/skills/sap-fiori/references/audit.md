# Audit an Existing Web Screen

Use this when the user asks to audit or review an existing screen. **Keep audits read-only until the user selects fixes.**
For a request to tidy up a screen ("rapikan") directly, follow the [edit path](../SKILL.md#pick-the-path).

For each responsive page, trace one task on desktop, tablet and phone within scope. Use [Android layouts](mobile/layouts.md), [actions](mobile/actions.md) and [interaction checks](mobile/verification.md) to assess phone and tablet UX. Verify [transitions](web/responsive.md#verify-the-transition). Keep browser, accessibility and data checks throughout. Apply the desktop floorplan and visual checks below only where applicable.

The Web rules to audit against are the ones in `rules.md` and the items of `checklist.md`: read both whole first,
and `visual-hierarchy.md` before step 3. Open any other topic reference or the page type's blueprint when a
finding needs its detail or its source page. Work through the six steps in order.

1. **Collect project rules first** (a UI skill, a design doc, brand tokens, a lint or
   architecture test): each rule you will compare against and where it is written. If there
   are none, say so. Name the applicable rule and its scope in the *Project rule* column.
   For incompatible sources with no settled decision, present [options for the user](../SKILL.md#ask-the-user-about-a-design-conflict)
   under “Open questions”. Two written rules that both cover the screen and disagree are such a case unless the project says which wins: a narrower scope supports a recommendation and does not settle it. Findings that depend on the choice get the status ⚪ Open (step 4) until the user answers.
2. **Scope the review.** For a UX or workflow complaint, trace the [user's task](human-centred-workflow.md)
   across the relevant screens, including where work resumes. Record the point of interruption
   and its consequence. If the complaint concerns a comparison or investigation, use
   [the role's question](dashboard.md#1-start-from-the-question) to judge floorplan fit even if the screen has no chart.
   Attribute each finding to the screen or transition that caused it.
   For a local visual issue, review the affected screen and state.
3. **Inspect the screen** in this order: floorplan fit (`page-catalog.md`) →
   header and title → visual hierarchy (L1–L4, the emphasis budgets, table content formatting)
   → action placement and button styles → components per need → forms and validation →
   messages and states (loading, empty, error, success) → UI text → visual tokens and density
   → responsiveness and accessibility (WCAG 2.2, touch) → numbers the role monitors or decides
   from (`dashboard.md`; §6 there says how to classify).
   - Always read the code, and note where each finding sits (file:line or the element).
   - Review [UI copy](shared/ux-writing.md) in context. For unclear wording, quote the original, explain the likely misunderstanding and give a replacement in the UI language. Distinguish editorial suggestions from guideline violations.
   - **Visual hierarchy** (`visual-hierarchy.md`): write the screen's L1–L4 map as it is
     built, one line per level in the format of §6, and say where it differs from what the
     role's task needs. Count every emphasis channel against the budget table (§3), check the
     table content against §4, and go through the mistakes in §8. The squint and phone checks
     (§7) need screenshots: without a render, list them as unverified.
   - When the screen can be rendered and the user agrees, run
     `node <skill>/scripts/inspect.mjs <page> --out <a folder outside the project>` (flags and
     results: `scripts.md`; for a page behind a login, the user logs in first, in a browser the inspector opens: §7 there). It changes nothing in the project. Open its screenshots, then check the states and the keyboard path
     it cannot reach. For a task traced in step 2, `--walk <file>` performs its steps (`scripts.md` §6): it acts on the screen, so run it on test data only, never on live records.
   - Never infer runtime behavior (layout at a width, focus order, announcements) from code
     alone; mark it unverified instead. Before you report what a handler does (deletes,
     discards, saves), reread it: say only what the code shows.
   - Check applicable contracts and approved constraints in the implementation. For example, confirm that the font loaded and that locale formatting covers every value. Cite the evidence for a discrepancy.
4. **Classify every finding** with exactly one status:

   | Status | When | Default action |
   |---|---|---|
   | 🔴 Violation | Breaks an applicable Fiori requirement, an accessibility criterion, or a settled product constraint such as which role may act | Cite the governing source and recommend a fix |
   | 🟡 Conflict | A written constraint or approved exception conflicts with the applicable SAP rule | Cite both and follow [the conflict procedure](human-centred-workflow.md#ask-about-a-project-rule-that-differs). Identify the scope of an existing user decision |
   | Usability finding | A participant session or reproducible walkthrough shows a concrete task interruption outside a written rule | Give the evidence and consequence, then propose a change and a way to test it |
   | 🔵 Suggestion | Moves the screen closer to Fiori without fixing a user problem, including Fiori house style | Optional |
   | ⚪ Open | Viable answers to an open question (step 1) change whether the finding stands or which status it gets. Look for a stated priority or an approved decision first | Cite the question by its ID. After the answer, give the same ID its status or close it |

   Read the governing clause to distinguish SAP requirements from recommendations. Judge desktop style against Horizon and compact or adaptive UX against the selected Android guidance. Prioritize by impact on the task and report explicitly authorized deviations with their scope.

   Keep the report proportionate: merge findings that share one cause and one fix, and leave
   out anything a person would not act on.

   A conflict needs a written project rule. Cite that rule before classifying a conflict.
   - **Exception:** when the project rule makes the screen fail WCAG 2.2 AA, the finding is a
     🔴 Violation. Its source is the WCAG criterion, and the *Project rule* column names the
     rule that causes it.
   - Other risks a project rule leaves (data loss, accessibility concerns that still pass AA)
     stay a conflict. Say the risk in the recommendation so the user can weigh it.
5. **Report** in the user's language, one table per screen, most severe first:

   | ID | Status | Area | Finding | Guideline or task evidence | Project rule | Recommendation |
   |---|---|---|---|---|---|---|

   - *ID:* unique across the whole audit, prefixed with a readable screen name, never initials
     (`ProductEdit-1`, `OrderDetail-1`, not `PE-1`), so the user can pick findings and copy
     them into tickets without ambiguity.
   - *Area:* the part of the screen (header, table toolbar, form, footer, empty state...) and
     its code location, `file:line` or the element (`product-edit.html:42`, `#btnSave`), so a
     developer can fix it. Every row has a code location: a finding about the whole screen
     ("all UI text", "the whole page") lists the first places it shows (`:12`, `:30`, `:44`),
     and a row that bundles several small points gives one for each.
   - *Guideline or task evidence:* cite the applicable guideline and WCAG criterion for standards findings.
     For usability findings, identify the session or walkthrough, starting state, action and observed outcome.
   - *Project rule:* the rule and where it is written, or "—" when the project has none.
   - *Recommendation:* the concrete change or the existing decision to retain. Refer an open choice to its question by ID.
     For a Conflict that is asked: the option you recommend, with its reason.
   - Before the table, an **inspection scope** note: what you checked (code, rendered screen,
     widths, states, keyboard, screen reader) and what stayed unverified, then the L1–L4 map
     from step 3. When step 2 traced a task, put its [walk tables and task result](human-centred-workflow.md#walk-the-task) after the map
     and cite their step numbers in the findings.
   - After the table: open questions (unresolved rules or hypotheses about users), the count per status, the
     fix order (prioritise observed task interruptions, data safety and accessibility by impact; an Open finding waits for its question),
     and the questions needed to resolve outstanding conflicts.
6. **Stop and ask** which findings to fix, by ID ("fix Orders-1, Orders-2, OrderDetail-3").
   For an authorized fix, choose among valid Fiori options using the task evidence. Ask only about a material business fact or binding conflict that is still open.
   Then fix only the selected findings:
   - Change shared components or tokens only as far as a selected finding needs. Before
     changing one, list the other screens that use it. If the change would alter those
     screens beyond the selected findings, name the screens and the effect and ask first.
   - Do not fix unselected findings along the way, even when they are in the same file.
   - Verify the result the way the project verifies UI (tests, screenshots), and report what
     was not verified.
