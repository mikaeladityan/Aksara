# Learning from a missed design decision

**Before work**, search the project's existing design notes, review findings or lesson log for the screen, role, action and symptom. Follow a matching entry to the rule or decision it points to. Reuse a rule only where its trigger applies.

**When a miss is confirmed**, identify the decision the agent overlooked, where it should have been made, and what demonstrated the consequence. Use a user correction, accepted review finding, or reproducible walkthrough with its starting state and observed result. A hypothetical example belongs in discovery as a question. A new product preference belongs in the feature's decision record.

| Record once | What to capture |
|---|---|
| Miss and evidence | Screen, role, state, expected and observed result. Link the review, source line, screenshot or task step. |
| Cause and scope | What the previous plan, source lookup or check failed to cover. Distinguish a confirmed cause from a hypothesis. Name the platform and condition where it applies. |
| Rule and owner | Write one actionable instruction. Choose the file and heading read **before** the next agent can make the same mistake. Link the SAP basis for a design rule, or the contract for a product-specific rule. |
| Guard | Give a scenario that would have exposed the miss, its expected outcome and the check's result or pending prerequisite. |

**Fold the rule into the workflow.** Search the owner first and strengthen an existing line when it covers the same case. Use the discovery topic for a missing question, the platform catalog or blueprint for a pattern, a project adapter for implementation, or the relevant verification step for a missed observation. Keep the evidence and a pointer to that exact section in the project record. If the original rule was already sufficient, fix its missing route or check and point the entry there. When code matching can find the violation, such as a raw color value where a theme token belongs, propose a lint rule or test to the project's owner as well: a check runs on every change, while a sentence can be skipped.

Make these edits when maintaining the owning files is in scope. In a read-only audit or a consuming project with a separately installed skill, report the proposed owner, wording and check. Mark the fold pending until the owner actually contains the rule. On close-out, follow the same route a future agent would take, find the owner and replay the guard when its runtime is available. Record what remains unverified.

### Evaluating a change to the skill

When changing how this skill makes decisions, replay the original case. Then try the same principle on two other tasks. Give the agent the task and project facts without the expected design. Write the cases and reviewer criteria for that run outside the skill folder and delete them afterwards, so no agent that reads the skill can see an expected answer. Cover an operational list, an object edit and a handoff across roles.

Review each run on three dimensions, separately:

| Dimension | Evidence to inspect |
| --- | --- |
| Workflow execution | Did the agent establish the task and finish condition, read the project evidence and the SAP usage conditions, label assumptions and run the applicable checks? A miss here points to instruction routing. |
| Decision quality | Does the pattern fit the work? Is the deciding evidence relevant, and was a material alternative weighed? Are grants and states respected? Did the agent settle routine design details itself, and did each question resolve a real product dependency? |
| Task outcome | Can the role finish, understand the states and outcomes, recover from failure and interruption, and resume in context? For a plan, assess the proposed path and mark implementation unverified. For a build, inspect the render and exercise the task with a fixture. |

Keep standards findings, functional failures, visual preferences and usability evidence apart: one combined score can hide a serious failure. A walkthrough records an assessment, a browser run records what the interface did, and only a participant session shows what a person understood and accomplished.

### Recorded example from this skill

A product audit missed the visual hierarchy because the reviewer opened topic references only after identifying a finding. The [audit procedure](../audit.md) now asks for the hierarchy check before classifying findings. Verify that the reviewer identifies L1–L4 even when a request only asks for a general review.
