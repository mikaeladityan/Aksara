# Search, refinement and saving

## Search and filter

Read [SAP Search](docs/v26-4/patterns/search-pattern.md#usage) and [Sort and Filter](docs/v26-4/patterns/sort-and-filter.md#usage).
Use search for a known term. Use filters for narrowing a long collection by several properties.
Keep a frequent search visible or expose it through the relevant app bar. Clarify its scope.
Show suggestions only from available, permitted sources. Prevent stale responses from replacing newer results.

For the complete sort and filter flow, use a full-screen dialog on compact windows and a modal on larger windows.
Present sorting first when available. Group filters by how people narrow results.
Keep pending choices distinct from applied criteria. Close leaves the applied query intact.
Follow the discard behavior for changed values. Reset restores the defined defaults.
Apply updates the results and exposes the active constraints. Keep a clear route back to all permitted results.
Use a result count only when the query can supply an accurate total for the pending selection.
A plain localized Apply label is a practical adaptation when counts are unavailable.
A shortcut for one common criterion can coexist with the complete flow.

## Create and edit

Read [Create, Behavior and Interaction](docs/v26-4/patterns/create.md#behavior-and-interaction) and [Dialogs](docs/v26-4/components/system-components/dialogs.md#usage).
Use an app-bar add action or a floating action button when creation is central. Avoid duplicating the entry point.
Align field order with the resulting object. Keep labels visible after entry.
Prefer a full-screen form for complex compact tasks. In expanded list-detail, consider editing within the detail pane.
Use a short initial form only when the business contract supports completing the record later.

- Give the form a purpose-specific title. In a native create dialog, place Close and Save in the top app bar.
- Keep the current field, error and submission action reachable with the keyboard open.
- Distinguish optional input from required input before submission. Explain constraints before a costly error.
- Close a pristine form directly. Confirm discard for unsaved edits. Apply consistent behavior to Back and dismissal.
- Establish the allowed draft lifetime and storage boundary. Flag missing recovery support for interruptions. Avoid storing sensitive drafts without authorization.
- Use a confirmation dialog for a consequential decision that warrants interruption. Name the action, affected object or selection, and consequence.

## State and recovery checks

These are implementation checks. The project's service contract determines supported transitions.

| State | Feedback and next step |
| --- | --- |
| Initial load or refresh | Distinguish loading from empty. Keep safe prior results identifiable during refresh. |
| Empty collection | Explain what belongs here. Offer creation only to an eligible role. |
| No matches | Keep the search and filters available for correction. |
| Invalid input | Link the error to its field. Preserve valid entries and direct attention to the first error. |
| Pending write | Show progress for the affected action. Prevent accidental duplicate submission. |
| Confirmed success | Show the resulting record or updated destination. Announce the outcome once. |
| Known failure | Preserve recoverable input and offer a specific correction or safe retry. |
| Unknown outcome | Explain uncertainty. Check authoritative status before repeating a potentially committed write. |
| Permission or version changed | Stop stale actions. Refresh the affected state and offer only permitted recovery. |

Use the app's language and domain verbs. Prefer a short action label that predicts the outcome.
Keep blocking problems visible until resolved. Reserve transient feedback for information that requires no action.
