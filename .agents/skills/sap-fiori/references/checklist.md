# Checklist

For a responsive page apply desktop floorplan rules to desktop. Check [Android interaction patterns](mobile/verification.md) on tablet and phone and [continuity](web/responsive.md#verify-the-transition) between layouts. Apply browser accessibility and task checks to every layout.

Go through this list on the final version of a page before you report (Workflow step 7; in a scoped
check, the items the change touches), and use it as the list of rules when you audit a screen (`audit.md`). Every item restates a rule
from `rules.md` or the reference named there; the source pages are linked from those files.

Fix in this order. Critical: task completion, data safety, and WCAG AA. High: actions,
messages, and states. Medium: hierarchy, house style, and text.

- [ ] The page type fits the task and the page has one static heading. If the floorplan choice was open,
      record the deciding trade-off. When mockup approval applies, verify that the user approved the revision
      whose applicable mockup interaction checks passed.
- [ ] For a revision, compare the [chosen reference](revising.md#1-find-the-reference) and the render
      at matching widths and states (`revising.md` §4). Account for differences in shell, action placement and interaction scope.
- [ ] When integrating a mockup into an app, trace each changed control in the diff to the primitive or wrapper
      it renders. Replace any duplicate of an available control. Check selector scope even in stylesheets imported
      by a component: an ordinary CSS import still applies globally. Move screen-only rules on `body`, `:root` or
      bare elements onto the component. Reserve global stylesheet additions for shared concerns.
- [ ] For a new or changed workflow, [walk the priority task](human-centred-workflow.md#walk-the-task) through its outcome,
      next step and the conditions that apply.
      Record the initial state, expected and observed result, and which conclusions still need participant evidence.
- [ ] Hierarchy: one L1 title and at most one key fact (on an approval page, the measure being
      authorized when the object has one: amount, quantity, days); the L2 block and primary action first; emphasis budgets kept (`visual-hierarchy.md` §3); table content
      formatted (identifier, key object number, object status, right-aligned numbers).
- [ ] Actions: at most one Emphasized button per page (a dialog has its own), never next to
      Accept/Reject; decision pairs of equal weight; finalizing actions in the footer, global
      actions in the header (display-mode Approve/Reject too, unless the whole page must be
      reviewed), item actions in the table toolbar or row.
- [ ] Components fit the job (selection control by option count, responsive table by default,
      dialog only for short tasks). A list report's filters open in a dialog on phones, from a
      header button with the active-filter count. Forms: grouped, labels above, required markers once,
      validated on Save/Create with the message popover (value states only in partial-edit
      areas and small dialogs).
- [ ] Record the observed results of the applicable blueprint interaction checks on the delivered page.
      Reuse the mockup scenarios when available. See [List Report](blueprints/list-report.md#11-list-interaction-checks)
      and [Object Page](blueprints/object-page.md#11-section-navigation-checks).
- [ ] User work is safe: locale-aware number parsing that accepts valid entries and shows
      errors for malformed ones; Cancel/Escape never drops typed work unasked (a partial-edit
      dialog may revert changed object fields; a typed reason or comment survives every close
      path unless the user confirmed discarding it); submitted fields lock while saving and focus
      stays on a real control; the write throws on failure; a failed save keeps the entries and
      reports no success; an unknown outcome stays pending and is looked up by ID (a save that
      stays on the device has none, and the report says so); a version
      conflict keeps the user's changes; create/edit/delete follow the object handling pattern;
      a new object never gets the ID of a deleted one (create, delete it, create again).
- [ ] Numbers the role monitors or decides from (`dashboard.md`): each has a definition, a unit, a period, and a
      comparison or a reason for none; where the plan has a problem rule, the most urgent problem shows at first glance in the cue the floorplan supports; zero, no value, old
      data, and a failed refresh are told apart; the numbers were checked against expected values worked out apart from the page (`dashboard.md` §5) or are
      reported as unverified.
- [ ] States: loading, empty, error, success; each message in the right control; value states
      with text or an icon; busy indicator only after about 1s.
- [ ] Semantic tokens, one density, rem, the 72 or project font. UI text in the project's or
      the user's language: verb-first buttons, problem + solution messages, locale formatting.
- [ ] WCAG 2.2 AA: no horizontal page scroll at 320px (1.4.10); text contrast ≥4.5:1 with
      status text in `sap*TextColor` (1.4.3); 3:1 for large text and the cues that identify
      controls and states (1.4.11); focus visible (2.4.7) and never hidden by sticky parts
      (2.4.11); targets ≥24px or spaced (2.5.8); dragging alternatives (2.5.7); no redundant
      entry (3.3.7); zoom allowed and 200% text works (1.4.4); text spacing (1.4.12); status
      messages announced (4.1.3); keyboard and screen reader paths per the component page.
- [ ] Touch (Fiori cozy defaults to 44px, WCAG 2.5.8 has its own minimum and spacing exceptions): 44px targets, 16px input text, sticky footer padded
      above the safe area, hover only behind `(hover: hover)`; OS dark, contrast, and motion
      settings followed where the app offers an automatic theme.
- [ ] `scripts/inspect.mjs` shows no FAIL of yours on the final version (or the reason it could not run
      is reported), every screenshot was looked at, and the report describes that final run. On a page
      that existed before, the earlier findings are listed (`workflow/verifying.md` §2 says whose a finding is).
