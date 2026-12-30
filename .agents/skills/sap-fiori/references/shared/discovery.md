# Discovery before choosing a screen

Start with the role's question or job in their own words. Read the brief, nearest working screen, data source and prior decisions. Record what each establishes and where the evidence stops. A screenshot can establish the presence of an action, while its availability for another role needs a grant, contract, or user answer.

For substantial work, write a short task brief in the plan or reply. Name the role, trigger, job, information and eligibility conditions needed to act, and an observable finish. Link the canonical requirements, grants and data operations that establish those facts. Code shows what happens today. An accepted decision, requirement or user evidence establishes what should carry forward. Verify that the components and backend support the chosen behavior, including persistence, locking and recovery when relevant.

For a flow redesign, a request for a simpler flow or a common ERP process, [research reference flows](../workflow/reference-flows.md) from SAP and comparable ERPs before choosing the flow.

Before proposing a design, list the weak points of the request with their evidence: a risky assumption, a conflict with the product context or another module, or a cheaper path to the same outcome. Say "no weak point found" when there is none. Never invent an objection.

Use one table in the existing plan, review or project document. For a new flow consider each topic below. The topics follow the context of use in ISO 9241-11: users, goals, tasks, resources and environment. A precise edit needs only the decisions it changes and any dependent rows. Split a topic when its choices have different evidence or status. A decision that spans two screens has one row with both screens named.

| Coverage topic | Decision to establish |
|---|---|
| Task and outcome | Who starts, why now, what must they know or do, and what observable result finishes the work? |
| Users and context of use | How often does the role do this task, with what expertise, and how many items per day or per list? What interrupts the work, and on which shared or constrained device? |
| Entry, handoff and return | Where does each role start or resume, including direct entry without history? Which selection, filters or draft must survive? |
| Layout and hierarchy | Which information must be visible together or reviewed first? Which platform layout fits those conditions? |
| Elements, data and permissions | Which source supplies each value, with what scope, freshness or unit? Who may see or act in each state? |
| Actions and recovery | Which object or selection is affected? When is the action available, reversible or final? What happens on success, cancellation, rejection or unknown outcome? |
| States and wording | How does the person distinguish loading, first-use empty, no matches, errors and completed work? What can they do next? |
| Device and accessibility | Which surfaces, window sizes, breakpoints, input methods and interruptions matter? What changes in navigation, content priority, focus, announcements or text size? |
| Verification | Which fixture, role, action and observable result can establish the decision? What requires real integration or participant evidence? |

### Record coverage

| Screen and decision | Status | Basis | Source read | Choice or missing fact | Check |
|---|---|---|---|---|---|
| Order detail, position of Approve (illustrative) | Partial | Conditional SAP guidance | Object Page, Footer Toolbar → In Display Mode | Must the reviewer inspect all page content? | With an eligible order, verify the action is available in the toolbar appropriate to the answer. |

This Web example uses the [Object Page source](../docs/page-types/floorplans/object-page.md#in-display-mode). Cite the SAP heading for presentation and the user, brief, contract or file and line for the business condition. Mark **Clear** when the choice and its evidence are known, **Partial** when a specific fact or source is missing, **Missing** when the decision is unexplored, and **N/A** with the reason. A planned check may still await execution when the design is clear. Reuse these rows during design. When a decision varies by surface, name the platform, scope and source in its row.

For role-dependent data, decisions and handoffs, complete the [permission matrix and transitions](permissions.md) in the same plan.

### Question rounds and handoff

Check canonical sources and earlier decisions first. Ask one focused question if a material gap remains. Record the answer and its scope in the affected rows, and continue the parts that do not depend on it. A provisional layout can proceed to a render check. An undecided grant leaves both its holder and its policy pending. Flag any existing exposure and identify the contract and enforcement checks needed. Defer changes to that policy, including withdrawing existing access, until the authority is established.

For a discovery-only request, deliver the brief, the applicable rows and any open business question. For a build, carry the decisions, scoped assumptions and checks into the selected implementation route.

## Hierarchy

Use the four levels as planning annotations across layouts.

- **L1 Orientation** identifies the current destination or object and its decisive state.
- **L2 Main work** contains the comparison, entry or decision and its principal action.
- **L3 Support** includes refinements, related evidence and secondary actions.
- **L4 Quiet** includes metadata, units and help. Promote a fact when it changes the decision.

For example, a due date can be context during lookup and decisive during dispatch.
Keep the status legible without color. Keep essential distinctions visible when text wraps.
