# Revising an Existing Screen

Read this before planning a new iteration or a restructure of a screen or mockup that already exists, and again
after a context compaction. It says which reference governs, what the next iteration carries forward, how a
proposal keeps its status, and how to compare the result. A small change needs §1 only when it depends on which design governs.

## 1. Find the reference

Start from the screen or mockup the user identifies. Follow the project's feature document to its
current design if the request only names the screen. Check the linked artifact's status. An approved
design governs implementation. A draft can serve as the starting point for another draft.
If neither exists, inspect the current route, its shared shell and controls, and the closest comparable screen.
Use the [design authority](../SKILL.md#design-authority) to resolve requirements against the platform guidance. A screenshot establishes what is visible
at that width and state. Use feature requirements or working controls to establish behavior.
Use what you find to [resolve the redesign goal or ask about the missing fact](human-centred-workflow.md#clarify-a-redesign).

## 2. Carry forward

In the page plan, link the reference and state the requested change. Identify the shell, theme,
components and interaction decisions the next iteration should carry forward. For a list, include
the primary action's toolbar, search and filter placement, views, sort and column controls, loading
mode and selection scope when applicable. Keep sample records fixed for visual comparisons. Use the original labels as a baseline and compare [revised wording](shared/ux-writing.md) in the same states.
Preserve the parts of the host outside the requested change. Record an in-scope conflict with Horizon against the relevant SAP page and the project requirement.

## 3. Keep the status of a proposal

Use the named reference for the current mockup when the user asks to explore a change to the written spec.
Identify the differing decision and keep its proposal status until accepted. When work continues across
sessions, put the reference link, status and decisions alongside the mockup in the existing feature
document or design notes. If the reference is unavailable, identify which decisions remain inferred.

## 4. Compare before presenting

Compare the result with the reference at the same viewport, scroll position and
selection state. Check the shell, primary action, supporting controls and mobile layout where
evidence exists. Exercise behavior the reference promises. Explain intentional changes and
correct accidental differences before presenting the mockup. The inspector checks generic rules
and cannot establish agreement with a project reference.
