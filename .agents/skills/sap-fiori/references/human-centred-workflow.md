# Design around a person's task

Use this workflow to decide what a screen should help someone accomplish. Keep the reasoning in the existing plan or review.
Scale the effort to the decision. Check a label change in context. Walk a changed handoff across both roles.

## Contents

- Understand the work, including [when to ask about it](#ask-about-the-work) and [a redesign](#clarify-a-redesign)
- Turn the evidence into a page decision (with [the decision record](#record-a-decision-with-its-source), "Ask about a missing business fact" and "Ask about a project rule that differs")
- Test the decision (with [interaction checks](#plan-and-verify-interactions) and [the task walk](#walk-the-task))

## Understand the work

Identify the role, the trigger and the question the person needs to answer. What counts as finished for them?
State the task as the role would, with no control or page in it. “See which deliveries need intervention today” is a task. “Open the list and filter by status” is one answer to it.
Trace how they do this today, including work outside the application when relevant.
Read what the project already records before you ask: its brief or README, feature documents, the fields its data has and the closest comparable screen.
Use the project brief, current screens, observations or support reports to identify where the task breaks down.
For a new workflow, use a realistic scenario and label what you assume. [Ask about a missing fact](#ask-about-the-work) that would change the design, and design the parts the answer does not touch.

Define success in observable terms before choosing a component. For example, a dispatcher can identify which delivery needs intervention and open the affected shipment.
For a read-only task, success may be learning an answer and leaving the page.

### Ask about the work

When a missing fact would change the design, ask a short, neutral question in the user's language, for a
new page as for a redesign. The question names who does the work, what must be finished, what a mistake
costs or whether a decision can be undone. It names no layout or component: the answer is yours to turn into
the design. For example, ask “Once a payment run is released, can it still be stopped?” and use the answer,
with the guidance that applies, to decide whether releasing asks for confirmation. When the project names several
roles or tasks, describe each by its work, in equal detail. If project evidence favors one, say which
evidence. If none does, give no recommendation. Keep decisions that depend on the answer open.
When the work is known, weigh competing design needs and [record your choice](#record-a-decision-with-its-source).

### Clarify a redesign

Start with what the requester already said. Check the relevant [project reference](revising.md#1-find-the-reference)
and the current flow. Use a linked issue, support example or acceptance check when it helps explain the difficulty.
A screen shows how the task works today. A past issue may already be resolved.

- **When the goal and problem are clear**, use that evidence in the existing plan and continue directly to the
  relevant design guidance. For a precise visual change, the requested result and the affected state can be enough.
- **When a gap would change what you design**, [ask about the work](#ask-about-the-work). For example, if the
  project identifies who edits a supplier but several tasks share the form, ask “Think of the last time this
  form slowed you down. What were you trying to finish?” If the task is already clear, ask only about the
  point of difficulty. Keep decisions that depend on the answer open.
- **When the flow itself is in question**, [research reference flows](workflow/reference-flows.md) for the same process before proposing a shorter one.
- **After the reply**, use the example to state the task, the obstacle and an observable sign of success in
  the plan. Resume the selected workflow as soon as those are clear. Ask a follow-up only if the answer still
  leaves a consequential gap. If the facts support more than one design, select one and record the tradeoff.

This adapts SAP's guidance on learning from people's daily work and validating a prototype with its intended
users. Reuse the same task in the [walkthrough](#walk-the-task) and in a participant session when available.
[SAP Learning, Applying Design Thinking to a Project](https://learning.sap.com/courses/design-thinking-for-business-innovation-live-experience/applying-design-thinking-to-a-project)

## Turn the evidence into a page decision

Start with the decision that would change the design. What must the person see together?
How often do they repeat the task? What would a mistake cost, and can they recover?
Use the answers that matter for this page. Reuse an approved project decision where it applies.
When the evidence favors one design, explain which condition supports it and what evidence would make you reconsider.
For a reversible detail with little evidence, choose a reasonable starting point and exercise it with the relevant device, state and fixture.

See the [worked decisions](workflow/worked-decisions.md) when a change in role, entry path or save outcome could change the design.

For Web use the [page catalog](page-catalog.md) to match the work to a floorplan. In the plan, connect each consequential choice to its reason.

- Give the information needed for the decision visual priority. Use the [hierarchy guide](visual-hierarchy.md) to express that priority at each screen size.
- Place an action with what it affects, once the person has the information and permission to act. Use the [action and state patterns](patterns-and-states.md) for placement and feedback.
- Trace what happens after the action. Identify what should carry forward, what must update and where the person or next role continues.
  For example, when a reviewer needs to resume a filtered queue, keep the review criteria and refresh the affected records.
  If a record leaves the queue, explain why. Finish the flow when the person's goal is complete.

### Record a decision with its source

Before you sketch or build, complete the relevant [discovery rows](shared/discovery.md#record-coverage) in the page plan, or in the report of a small change. A settled decision includes the task evidence that makes the pattern fit.

| Screen and decision | Status | Basis | Source read | Choice or missing fact | Check |
| --- | --- | --- | --- | --- | --- |
| Warehouse setup, choice of floorplan (illustrative) | Clear | The brief describes a long task that is new to the planner | [Wizard, When to Use the Wizard Floorplan](docs/ui-elements/wizard.md#when-to-use-the-wizard-floorplan) | Five steps and a summary | On the runnable mockup, complete setup through the summary by pointer and keyboard. |

- **Basis** distinguishes an SAP requirement, recommendation or permitted option. Give the conditions and the task evidence that made the pattern fit. Cite a WCAG criterion for an accessibility check, a project contract for a business fact, and explicit approval for a deviation.
- **Source read** gives the SAP Web mirror path and the heading opened. Follow the source link beside the guidance. If SAP leaves a design choice open, describe the proposed use of the Fiori pattern and record the task evidence or missing fact. If the source was unavailable, keep that attribution pending.
- **Check** names what shows that the decided behavior works. For a control people operate, that is its [interaction check](#plan-and-verify-interactions) at each width or state where its behavior changes. Otherwise it is whatever shows the outcome, such as a step of the [task walk](#walk-the-task), a visual check, or a value compared with one worked out apart from the page. On a text wireframe, write what stays pending and what it needs (`SKILL.md`, Workflow step 3).

The consequential choices that would cost most to reverse after the build, at most three, such as the floorplan, the entry and return path, the placement of a decision action or the recovery from a failed write, also get a short decision summary under the table. Other choices stay as rows. A label or spacing decision needs no comparison.

| Field | What to write |
| --- | --- |
| Choice | The selected page or interaction pattern |
| Alternative | The strongest plausible alternative |
| Deciding evidence | The task condition that makes the choice fit better |
| Tradeoff | What becomes easier and what becomes less convenient |
| Reconsider when | The evidence or changed requirement that would reverse the choice |
| Verification | The observable behavior that shows the choice works |

Deciding evidence names a fact from this project: a file and line, a contract or a user answer. If it would justify the same choice for any screen, it decides nothing: keep the row Partial and name the missing fact. An alternative is strong when its *Reconsider when* describes a condition that could plausibly hold in this project.

For example, purchasing staff must find orders across suppliers, plants, dates and statuses:

- **Choice:** List Report leading to an Object Page.
- **Alternative:** Worklist.
- **Deciding evidence:** the brief says buyers search orders across the whole collection rather than work from an assigned queue ([When to Use Which Floorplan](docs/page-types/floorplans/when-to-use-which-floorplan.md)).
- **Tradeoff:** broad filtering, with more controls to learn and manage.
- **Reconsider when:** the role receives a bounded assignment queue and no longer needs broad search.
- **Verification:** find a specified order, open it, then return with the filters and focus intact.

For the warehouse setup row above, the alternative is an Object Page with sections, which allows free movement. The wizard costs the planner more steps but guides a first setup through its dependencies. Reconsider if this becomes a familiar task with independent sections.

Scale the record to the change. A new or restructured page covers the decisions in workflow step 3. A small change records only the choices it affects. Give the reason for each N/A and name the missing fact for an open decision.
For a reader who does not design, put the record after what they asked for (the sketch or the delivered page, with a plain explanation of how the work gets done), with the notes on decisions.

### Ask about a missing business fact

First check the project contract, approved decisions and available operations. If a missing fact materially changes the task, ask for the smallest product decision that resolves it. Describe the consequence for the people involved. For example, if the approval grant for supplier bank details is undocumented, ask “Who may approve a change to a supplier’s bank account?” The answer determines the handoff and which role can see Approve.

While the answer is pending, design and check the independent steps, such as entering the new account and correcting an invalid IBAN. Leave the approval operation pending. If a binding requirement conflicts with SAP guidance, follow the [conflict procedure](../SKILL.md#ask-the-user-about-a-design-conflict).

### Ask about a project rule that differs

Apply [design authority](../SKILL.md#design-authority). Cite the requirement and the platform guidance. Describe the effect on the person, recommend the Fiori option, and identify any shared rule or test that adopting it would change. Use an existing explicit decision within its scope. Otherwise ask before applying a deviation and continue independent work. An audit reports the discrepancy without changing either rule.

## Test the decision

Exercise the uncertain part with representative data, permissions and states. Use the first artifact the requested workflow produces.
Walk from the trigger to the success condition. Include a cancellation or failure when recovery matters to the decision.
After implementing a prototype, repeat the same task on the built screen.

### Plan and verify interactions

Use the selected blueprint and the controls exercised in the task walk. Where there is no dedicated
checklist, turn the relevant blueprint rules and planned triggers and feedback into test scenarios.
Cover controls used to navigate, choose, or complete work, including responsive variants that change those actions.
Start from the Check column of the [decision record](#record-a-decision-with-its-source): each decision that chooses such a control has its check there.

Set the expected result using [design authority](../SKILL.md#design-authority). Cite the governing rule
or approved decision, or the row of the [decision record](#record-a-decision-with-its-source) that set it. Keep WCAG 2.2 AA requirements. If an outcome depends on an unresolved business fact or binding requirement,
record the answer needed as a prerequisite. [Ask about the missing fact](#ask-about-a-missing-business-fact) and run the
checks whose outcomes are settled.

- **Mockup.** Test the user-facing behavior with fixtures that can show the expected outcome.
  A simulated request can still verify visible feedback and the next action.
- **Implementation.** Identify the checks that require real integration or persisted state, and record why.
  Test these on the delivered flow in step 7. A missing browser or broken mockup leaves a mockup check blocked.

Record the mockup version, viewport, input method, starting state, action, expected and observed results.
Give each mockup check a result. Use **Pass**, **Fail** when the observed result differs, or **Blocked**
when a missing prerequisite prevents the run. Record why a check does not apply when a control or state
is absent by design. Use task-walk or inspector evidence for the interactions and outcomes it actually exercised.

### Walk the task

At Workflow steps 4 and 7, and when an audit traces a task, record the walk as below. For a small change, walk only the decision or handoff it touches. Set up before you judge the route.

- **Task and success.** Take both from [Understand the work](#understand-the-work). Mark wording you inferred.
- **Person and starting point.** Say who they are, what they already know or have with them, where they arrive from and on which device. A first-time and a returning user take different paths, so choose one.
- **Intended actions.** List the actions the design expects, in order.

Take one intended action at a time and judge it as that person. On a built page, judge what you observe: with a browser, let the inspector perform the intended actions (`scripts.md` §6) and read what the interface did after each one. That record is evidence for Feedback, from one run on test data; Try, Notice and Connect stay your judgment of the person. On a plan or mockup, judge what is drawn and what the plan specifies, and say which. Answer yes, no or unknown. Name the cue behind a yes and the evidence an unknown still needs.

1. **Try.** Would they know to aim for this intermediate result now? A step the system needs and the person has no reason to expect fails here.
2. **Notice.** Would they discover the action from the cues in this state and at this width? A labelled way to reach it counts. An action with no cue fails.
3. **Connect.** Would they link the action to the result they want? Compare its label, identifiers and conventions with what the person brings.
4. **Feedback.** After acting, would they see a response and read it as progress on their goal?

A “no” is a break, and so is an action no route reaches. For each of those rows, fill the last column with what the person most likely does next: recovers, takes a wrong path, asks someone or gives up.
Follow a wrong path to where it ends. A task that finishes with a wrong result the person does not notice is the costliest break, so name that result. After a break, continue with the next intended action and state what you assume, such as “assuming the right delivery is open”. Finish the walk before proposing changes.

Report the task, the person and the success condition, then one row per action in order. Include the actions the person gets through, so the reader sees how far the attempt reaches. A row with no break has “—” in both of the last two columns.

| # | The person wants to | Action and cue | Try | Notice | Connect | Feedback | Break | The person then most likely |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | See which region drives the rise | Bars named by region, sorted by overdue amount (`overdue.html:52`) | yes | yes | yes | yes | — | — |
| 2 | Inspect that region's invoices for the same period | Selects the bar and the invoice list opens (`overdue.html:88`) | yes | yes | yes | **no** | The list drops the period filter without saying so | Compares the wrong month and reports the wrong cause |

Then fill a second table with one row per condition below, at the action it affects. Leave out a condition the task cannot meet. On a plan or mockup, answer from the plan; a condition the plan does not cover is an open break.

| Condition | At # | The person sees and can do | Break | The person then most likely |
| --- | --- | --- | --- | --- |
| Nothing yet: first use or an empty result | | | | |
| Failure or cancellation: rejected input, a failed request, or the person backing out | | Can they recover? | | |
| Slow: the response takes several seconds | | What do they see, and what happens when they act again? | | |
| Interrupted: they leave and come back, or reload, with work entered | | What does the agreed save behavior keep? | | |
| No permission: start where access ends | | Do they learn it before investing work, and what is their next step? | | |
| Keyboard only: no pointer or touch | | Which intended action has no keyboard route, and where is focus after an action that changes the page? | | |

A filled row reads: Slow, at 2, “the list stays as it was for several seconds”, “nothing shows that the request is running”, “selects the bar again and opens a second list”.
For the keyboard row, use the focus order of the page plan (`accessibility-and-devices.md` §4) and, on a built page with a browser, the same walk run with `--keyboard`. Without a browser, name what the keyboard pass (§5 there) still has to check.

Close the walk with one line, **Task result**: one of the labels below, measured against the success condition, with the rows that decide it.

- **Completes.** The person reaches the success condition with no break.
- **Completes with difficulty.** They reach it after recovering from at least one break.
- **Wrong result, unnoticed.** They believe the task is done while the success condition is not met.
- **Does not complete.** The success condition is not met and they know it: they give up, wait or need someone else.
- **Undetermined.** A row that decides the result is unknown. Name the row and what would settle it. The result you expect may follow.

Name any condition under which the result is worse.

Record what supports each conclusion. A requirement describes intended behavior. Owner approval settles a product choice. A walk is your reasoning about a person: it finds missing cues, mismatched words, silent results and dead ends. Report it as a walkthrough, without a success rate.
A browser walkthrough shows what the interface did. A participant session shows what someone understood or managed to do. Keep an inference explicit when the available evidence cannot settle it.

When participants are available and testing is in scope, give an actual or likely user a goal in their language.
Leave the choice of controls to them. Observe completion, hesitation, assistance and recovery, including relevant access needs.
At a point of difficulty, ask what they expected. Revise the design, record the change and repeat the affected task.
When no session in scope takes place, record the observed behavior and leave a neutral task for a later session.

To claim an improvement, compare the same task under comparable conditions. Choose a measure tied to the original difficulty.
For example, count how often someone must re-enter information to finish a handoff. Revisit the outcome with live feedback when available.
