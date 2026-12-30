# Fiori for Web

Use Web floorplans and blueprints for desktop. Apply the [responsive guide](responsive.md) for every page, with Android patterns for phone and tablet. Keep the Web implementation, browser accessibility and verification throughout. For phone or tablet alone, use the Web sections needed for the host implementation and checks.

## Before work

For a [Fast change](../../SKILL.md#pick-the-path), follow only the affected rule and the [focused check](../workflow/verifying.md#3-scoped-check). The steps below apply to Standard work.

- For a revision, [identify the reference](../revising.md#1-find-the-reference). Read [baseline checks](../workflow/verifying.md#2-whose-findings) before editing.
- Read the affected sections of the [Web rule catalog](../rules.md) and add the chosen blueprint and references for the touched layers. For a new page or broad audit read the whole catalog, then the blueprint or [audit procedure](../audit.md). Reopen the relevant catalog and active reference after compaction.
- Search the [Web v1.154 index](../docs/INDEX.md) by subject and open the relevant heading. Find the [desktop example](visuals.md) for the chosen blueprint, [resolve its image](../scripts.md#media-on-demand) with the `web` platform and inspect the returned file. Search the full source before claiming it omits a behavior. Use the [design principles](../rules.md#design-principles) to compare viable patterns. [Record significant decisions](../human-centred-workflow.md#record-a-decision-with-its-source) with their usage conditions.
- Identify widths, inputs, components, project skills and checks for affected layers. Use project equivalents of the examples below. Where none exists, use the bundled guidance and nearest implementation, contract or test.

## Layer to skill map

| Layer | Example project skill | Guidance and evidence |
| --- | --- | --- |
| Task and roles | `feature-discovery` | [Discovery](../shared/discovery.md) and the [role matrix](../shared/permissions.md). |
| Flow and hierarchy | `frontend-design` | Select a [floorplan and blueprint](../page-catalog.md). Use [visual hierarchy](../visual-hierarchy.md), the [accessibility block](../accessibility-and-devices.md#4-accessibility-in-the-page-plan-and-mockup) and [common mistakes](../ai-defaults.md). |
| Data | `frontend-api-client` | Trace fields, units, empty results and totals. For monitored measures [define the question](../dashboard.md#1-start-from-the-question) and check the answer independently. |
| Navigation | `frontend-route` | Check entry, selection, return and [responsive transitions](responsive.md). |
| Permissions | `frontend-auth` | Check eligible and restricted roles with the same fixture and verify service enforcement. |
| Fields, forms and actions | `frontend-forms` | Connect [input and saving](../input-and-saving.md) and [interaction patterns](../patterns-and-states.md) to validation, persistence and recovery. |
| Components, theme and text | `frontend-ui` | Apply [component choices](../components.md), [visual foundations](../visual-foundations.md#themes), [UI text](../ux-writing.md) and the [stack adapter](../stack-mapping.md). |
| Verification and lessons | `frontend-testing`, `lessons-learned` | Run the checks below and route confirmed misses to the [lesson owner](../workflow/lessons.md). |

## Preview, build and verify

- [Walk the task](../human-centred-workflow.md#walk-the-task) through the outcome and next action. Follow the [mockup checks](../workflow/verifying.md#1-mockup-checks) including the chosen blueprint's interactions and annotated frames.
- When translating a prototype, find the project's existing primitives and form wrappers before implementing controls. Reuse them with component-local styling (Tailwind utilities in JSX for shadcn). See the [component map](../stack-mapping.md#4-component-map). For a standalone HTML deliverable with the kit, use its [components](../css-kit.md) and [bundler](../scripts.md).
- Use the [inspector](../scripts.md) or the project's assigned browser runner for the [scoped check](../workflow/verifying.md#3-scoped-check) or [full check](../workflow/verifying.md#4-full-check) and [checklist](../checklist.md). Compare with the baseline. Verify keyboard, touch, browser history, focus and WCAG criteria. Identify unavailable fixtures, roles, logins or runners. An incomplete inspector run supplies no pass.
