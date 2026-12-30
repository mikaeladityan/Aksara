# Verifying a Web Mockup and a Page

Run the browser checks below with the bundled inspector (`../scripts.md`) on the revision and test fixtures, or with the runner a project assigns. Use the same runner for a baseline, mockup or audit. Cite its observations. Mark a check pending only when what it needs is unavailable (Node 22+ or Bun; Chrome, Edge or Chromium; a login, role or fixture), and name what is missing. Run the other checks.

Read §1 at Workflow step 4 before you present a mockup, §2 before you edit an existing screen, and §3 or §4 at step 7 before you verify. Read it again
after a context compaction. [Workflow step 7](../shared/workflow.md) says which check a change gets. This file says what the mockup
checks consist of (§1), whose a finding is (§2), and what the scoped check (§3) and the full check (§4) consist
of.

## 1. Mockup checks

- **Run all applicable mockup interaction checks on the version you will present.** Follow the plan and the
  blueprint's checks ([List Report](../blueprints/list-report.md#11-list-interaction-checks),
  [Object Page](../blueprints/object-page.md#11-section-navigation-checks), or the selected blueprint). After
  edits, rerun affected checks. Changes to the shell, viewport behavior, section labels, sticky bars, fixtures,
  or controls can affect earlier passes. If the scope of the impact is unclear, rerun all applicable checks.
- Tie the interaction results, task walk, inspector screenshots, and reference comparison to the mockup
  revision under review. Refresh evidence affected by any edit. The default `--mockup` widths are 390, 599, 600, 768, 1023, 1024 and 1280. Override them for the host breakpoints and include the minimum supported width. Use a resize walk for state continuity. Show the annotated desktop, tablet and phone frames in scope, or
  share their paths, and identify the L1–L4 elements.

## 2. Whose findings

For [Fast changes](../../SKILL.md#pick-the-path), observe the affected state before and after the edit and use the focused check below. The inspector baseline below applies to Standard work.

On a page you built or restructured, every inspector finding is yours. On any other page, run the inspector
before you edit as well (`../scripts.md` §4): what that run already shows, apart from what you were asked to
change, is an earlier finding, and so is an audit finding the user did not select. Leave earlier findings as
they are and list them in the report with their rule. Fix each FAIL of yours, and treat each WARN of yours as a
problem unless you can defend it in one sentence. List an explicitly approved deviation with its scope. Report a WCAG 2.2 AA failure against its criterion.

## 3. Scoped check

**Fast changes.** Use the current project preview or a targeted test. Exercise the affected control and the nearest dependent state. For a label, compare its meaning, visible text, accessible name and wrapping in the narrowest relevant layout. Check a second rendering only where the control differs. Report any check that could not run. Stop here unless a wider dependency appears.

**Standard scoped changes.**

- Run `node <skill>/scripts/inspect.mjs <page>` (or the running app's URL) on the state you changed. Open the
  screenshots and look at the part you changed.
- Exercise the control you changed. Go through the items of `../checklist.md` the change touches.
- Record the observed result against the affected decision row and any changed role or state in the screen matrix.

## 4. Full check

- For adaptive layouts, include the [same-session transition checks](../web/responsive.md#verify-the-transition).

- Run `node <skill>/scripts/inspect.mjs <page>` (or the running app's URL for a framework app:
  `../stack-mapping.md` §11) on every state the page has (`../scripts.md` §2–§4: flags, results, exit codes). A run
  that did not finish is not a pass.
- Open every screenshot it lists; do the squint test (`../visual-hierarchy.md` §7).
- Exercise the risky paths the page supports, such as malformed number input, Cancel and Escape with entries, a
  failed save or a change in selection. For each check, record the starting state, the user's action, the
  visible result you expect and what you actually see on the delivered page.
  - In a small form, enter an invalid value and move focus to the next field. Look for a message beside the
    field that explains how to correct it. Save with the error present and verify that validation still
    prevents the save.
  - Complete an action that calls for a success toast. Capture it while visible over the updated page at phone,
    tablet and desktop widths, then watch it dismiss itself. Check the rendered text and background for 4.5:1
    contrast. If a missing theme token leaves the surface transparent, fix the color pair and repeat the
    action.
- Render the page with worst-case data loaded through the same boundary as the demo data (fixture, mock or API
  stub), never by editing markup. Use the cases the page's fields, contract and layout can meet, and spread them over
  the first visible rows, as real data does:
  - the longest vendor, customer or material name the contract allows, and a description in a non-Latin script;
  - an unbroken identifier: a long document number, IBAN or email address;
  - counts of 1 and the largest realistic value, which expose "1 items" and overflow; show an empty collection as
    a separate fixture;
  - negative, zero and the largest amounts, a currency without decimals beside one with two, and quantities
    with three decimals and their unit;
  - optional fields left empty;
  - more rows than one page holds, and the largest volume the contract allows when the list is not paginated.

  Take each limit from the schema or contract. Where none exists, use a long but plausible value and report the
  missing limit. Judge the result against [wrapping and truncation](../patterns-and-states.md#9-interaction-foundations)
  and [formatting](../patterns-and-states.md#10-formatting).
- Check that every asset the file references exists so the file works on its own.
- [Walk the task](../human-centred-workflow.md#walk-the-task) and its conditions on the delivered implementation,
  including the transition most likely to interrupt work. With a browser and test data, have the inspector
  perform the steps (`--walk <file>`, then with `--keyboard`: `../scripts.md` §6) and use what it recorded as
  evidence for Feedback and the keyboard row.
- Check the numbers the role monitors or decides from against expected values worked out apart from the page
  (`../dashboard.md` §5).
- Run the applicable interaction checks on the implemented flow, including the cases planned for this step. Go
  through `../checklist.md`. Cite the rule for a standards finding and the observed task and outcome for a
  usability finding. Mark unobserved runtime behavior as unverified.
- For a handoff, use the [transition record](../shared/permissions.md#transitions-and-handoffs). Follow the same object as each permitted role through a confirmed action and any correction loop. Check where the recipient resumes, what survived and what a restricted role can do. Mark fixture behavior and live integration separately.
- Revisit the discovery rows and the elements and permissions matrix. For each consequential choice, link its check result or name the missing prerequisite. Use the same fixture across roles when access is the variable under test.
