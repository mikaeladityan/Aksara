# One responsive page

Design all three layouts together for a page request. Read the [Web guide](guide.md) for desktop and browser implementation. For both tablet and phone, use the Android modules below. Follow an explicit scope restriction. A local correction only needs the layouts it affects.

Use the app's existing breakpoints or container rules. If none exist, use the [kit ranges](../rules.md) as the [default mapping](../../SKILL.md#select-the-platform). These are CSS layout ranges. Never convert Android dp values into CSS breakpoints or select UX by user agent. A tablet in a split window may need the compact layout. Honor a host's tablet layout in landscape.

## Android patterns on the Web

Read the applicable sections of [Android layouts and navigation](../mobile/layouts.md) and [actions and forms](../mobile/actions.md) while planning the page. Follow the [local visual checks](../mobile/guide.md#local-sources-and-visual-checks) for both phone and tablet. Check the linked SAP usage conditions before choosing a pattern.

**Resolve overlap by responsibility.** Android governs phone and tablet layout, navigation, touch interactions and presentation of actions. Web blueprints govern desktop. For example, a desktop blueprint's small-screen table advice yields to the Android object cell pattern for mobile lookup. Keep an aligned comparison when the task depends on it. This combination is the skill's design choice. Record any separate deviation from the applicable guidance.

Use the [browser mapping](../mobile/platforms.md#mobile-web-adaptation) with the host's shell, brand, components, design tokens and CSS units throughout. Preserve semantic links, Back and Forward, keyboard access, form submission, accessible dialogs, visible focus and zoom. Never introduce a native SDK, system Back interception or a separate application for a browser layout.

## Plan each task

Write the change in content priority, controls and navigation for each layout in the same plan. These are examples. Choose by task and available space.

| Task | Desktop · Web | Tablet · Android | Phone · Android |
| --- | --- | --- | --- |
| Find a purchase order | List Report across suppliers, or a Worklist for an assigned queue | Object cells. Stack list and detail at medium size. Show adjacent panes when expanded and both are usable. | Prioritize identity, distinguishing data and status in each object cell. Open detail sequentially. |
| Refine the list | Filter Bar | Sort and filter in a modal when space permits | Full-screen sort and filter. Keep pending choices separate until applied. |
| Review and decide | Object Page with eligible actions | Show the selected object and relevant evidence together where useful | Compact object header, essential evidence and reachable actions. Keep confirmation and recovery available. |
| Create or edit | Form in the appropriate floorplan | Edit in the detail pane when expanded, otherwise use a focused form | Full-screen form for complex work. Keep the current field, error and action clear of the virtual keyboard. |

Keep one owner for filters, sort, selected IDs, draft, validation, pending operation and results. Resizing alone cannot submit, discard, alter permissions or add history. Maintain one accessible control per action. When the trigger disappears, restore focus to its visible equivalent. Reuse the same data source, terminology, units, grants and confirmation across layouts.

## Verify the transition

1. Use the same role and fixture on phone, tablet and desktop. Check the minimum width and both sides of each changed breakpoint. Include tablet portrait, landscape and split windows where supported. Check touch and keyboard, zoom, long labels, virtual keyboard and focus visibility. Apply [Android interaction cases](../mobile/verification.md#full-check) alongside the [browser checks](../workflow/verifying.md).
2. Filter, select a non-first result and open detail. Resize **the same session** across boundaries and back. Check identity, query, order, focus, return position, browser history and duplicate controls. Try direct entry without list history.
3. When editing, resize with unsaved input and during a pending operation. Verify retained field values, errors, one write and a single announcement. On eligibility changes, recheck the grant and remove stale restricted data.
4. Use [browser walk](../scripts.md) actions such as `{"resize":768}` or the project's runner. Record widths, input and observed outcomes. Separate page loads establish layout coverage only. Mark unobserved transitions pending.
