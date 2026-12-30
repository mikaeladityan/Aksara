# Permissions and handoffs

Follow one record across roles and layouts. Keep the same grants and lifecycle rules on every client. Recheck eligibility when a record or role changes. A narrower layout cannot authorize a new action.

## Elements and permissions per screen

For each affected data field, component or action, name its source and the grant or state that controls it. Group elements with identical sources and behavior. Add a column per actual role, including a restricted role when the contract defines one. Use explicit cell values such as visible, read-only, actionable when eligible, hidden, or unknown with a question. Keep the UI check and the contract check distinct.

| Element | Data or policy source | Reviewer | Observer | Check |
|---|---|---|---|---|
| Order total (illustrative policy) | Order summary, amount and currency | Visible | Visible | The total and currency agree with the selected order. |
| Approve order (same example) | Approval grant and the order's pending state | Actionable on a pending order | Hidden | Open the same pending order with each role. Check the resulting decision for the reviewer. |

Use the actual policy for the feature. A guessed right, status transition, data source or threshold remains an open question.

## Transitions and handoffs

When the work changes role or lifecycle state, add the applicable transitions to the same plan. Cite the lifecycle and grant for each operation. Include validation, cancellation, rejection, an uncertain response, interruption and return where they change ownership or what someone can do next.

| Current state | Authorized role and action | Next state | Who continues and where | Visible feedback, retained context and recovery | Contract or open fact |
| --- | --- | --- | --- | --- | --- |
| Draft expense report (illustrative) | Employee submits the report with its receipts | Awaiting approval after confirmed save | Cost-center manager opens the report from the approval queue | On a timeout, retain entries and check the submission by operation ID before offering retry | Example assumes a submission grant and status lookup. Verify both in the project. |

## Handoff example

A reviewer approves a pending request. An observer can only read it. These are sample policies.
Trace entry from a filtered queue, eligibility at detail, decision confirmation and the next queue state.
If approval removes the item, restore focus to a logical neighbor or the empty result.
When the response is lost, resolve the authoritative state before offering another submission.
If the policy forbids resubmission, show the permitted recovery path.
