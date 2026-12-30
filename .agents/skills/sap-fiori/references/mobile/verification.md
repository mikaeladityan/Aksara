# Verification and reporting

Record the revision, surface, role, fixture, available width and expected result.
Capture a baseline before changing an existing flow. Keep unrelated findings separate.
Use authorized fixtures and tools. Respect the host project's browser, device and write permissions.
For visual changes, compare the rendered screen with the [local SAP examples](guide.md#local-sources-and-visual-checks) for the relevant size, orientation and state. Record intentional adaptations and verify interactions separately.

## Scoped check

Exercise the changed state, its trigger and its nearest affected neighbor.
For example, after a label change, check wrapping, accessible name and target reachability at narrow width.
For a static sketch, review hierarchy and transitions. Mark interaction and integration checks pending.

## Full check

Use for new layouts, changed navigation, selection, permission behavior, saving or handoffs.
Choose applicable cases below. Check both sides of the actual adaptive transition.

| Fixture and action | Observable result |
| --- | --- |
| Search, refine, open the second matching record, return | Same criteria, order, position and meaningful focus. |
| Resize while viewing a selected item | The same object remains identifiable. No duplicate history entry or competing controls. |
| Open a direct link with no list history | The authorized detail opens. Return has a meaningful destination without trapping navigation. |
| Supply similar names, long IDs, missing values and enlarged text | Identity and state remain distinguishable. Critical controls stay reachable. |
| Compare an empty collection with a zero-match query | Each state explains a different next action. |
| Change filters, cancel, reopen, reset and apply | Cancel preserves applied results. Reset uses actual defaults. Counts match the query scope. |
| Enter invalid input, correct it and submit twice quickly | Entered values survive. Only one intended write takes effect. |
| Interrupt editing and return, then cancel a dirty form | Recovery matches the draft contract. Discard requires an intentional choice. |
| Lose the response after a write | No false success or blind resubmission. The user can establish the outcome. |
| Change eligibility during review | Stale actions stop. The interface reflects the authoritative state. |
| Complete an item that leaves the queue | The next item or empty state receives useful focus. |

For native work, exercise system Back, rotation, text scaling, TalkBack and input method changes where supported.
For web work, check keyboard, touch, browser history, zoom, reflow and visible focus.
Inspect layout at the minimum supported width and around relevant breakpoints.
Use the applicable [platform checks](platforms.md). Browser emulation alone cannot establish native behavior.
Treat screenshot review, a simulated walkthrough, integration results and participant feedback as distinct evidence.

## Audit and report

Review [UI copy](../shared/ux-writing.md) in the affected states. Where wording could mislead the role, include the current text and a concrete replacement in the UI language.

For each finding, name the affected step, expected behavior, observed evidence, impact and smallest useful correction.
Prioritize blocked completion, loss of work and incorrect decisions before cosmetic discrepancies.
Distinguish SAP guidance, a binding project rule and a proposed adaptation. Cite the applicable source section.
For a blocked check, identify the missing prerequisite. Continue all independent checks.
Use a fresh output directory or a unique run ID for automated evidence.
Check the exit status and report identity before interpreting the result.
A malformed walk file can leave a previous Web inspector report in place.
Repeat the affected task after a fix. Report only results from the current revision.
