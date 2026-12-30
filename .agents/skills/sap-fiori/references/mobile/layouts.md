# Layouts and navigation

## Select the layout

Read [SAP Canonical Layouts](docs/v26-4/foundations/adaptive-layout/canonical-layouts.md) and [List-Detail Overview](docs/v26-4/layouts/list-detail/list-detail-overview.md).
Use the available window, including split-screen and insets. Check the smallest useful space for both panes.

| Work | Compact | Expanded |
| --- | --- | --- |
| Find an object, inspect it, then return | Show list or detail sequentially. Keep medium windows stacked under the SAP list-detail pattern. | Keep list and detail adjacent. Mark the selected record and match its identity to the detail. |
| Complete a task with related evidence | Keep the primary work accessible. Open supporting content on demand. | Give most space to the main task. Place supporting content alongside it. |
| Browse independent summaries | Use a clear reading order and meaningful groups. | Reflow summaries into a grid when independent scanning helps. |
| Compare aligned measures across records | Prioritize the comparison fields. Preserve headers, units and row identity. | Keep comparable columns aligned. Allow an accessible table where the task requires it. |

The comparison row is a task-specific adaptation. Replacing every table with cards can hide differences.
For a dashboard, check each measure's population, time period, unit and freshness.
Carry the same scope into drill-down. Distinguish zero, unavailable data and an empty selection.

## Destination or action

Read [Adaptive Behavior and Navigation](docs/v26-4/foundations/adaptive-layout/adaptive-behavior-and-navigation.md), [Navigation Bar](docs/v26-4/components/m3-standard-components/navigation-bar.md#usage) and [Navigation Rail](docs/v26-4/components/m3-standard-components/navigation-rail.md#usage). Use the [25.11 Navigation Bar](docs/v25-11/components/navigation-and-search/navigation-bar/usage.md#usage) guidance only for projects pinned to that edition.

- Consider a navigation bar for two to five frequent, peer destinations. Keep labels short and the selected destination identifiable.
- Omit the bar for one destination. Above five, consider a rail. Compact windows use a bar or a modal rail.
- For three to seven destinations on medium and larger windows, consider a navigation rail. Above seven, use the expanded rail. Retain an established shell when it serves the task.
- Keep filtering, creation, submission and item actions within their owning screen. Avoid placing commands among destinations.
- Avoid competing navigation systems for the same destinations. Respect the host app's navigation contract.

## List to detail

For mobile lookup, read [List Report and Object Details](docs/v26-4/layouts/list-detail/list-report-and-object-details.md#adaptive-design). Use SAP's [Object Cell](docs/v26-4/components/list-view-cells/object-cell.md#usage) for record selection.
Prioritize identity, a differentiator and a decision-relevant status. Add an independent secondary action only when useful.
Separate the open target from selection and secondary controls. Provide a visible alternative to swipe or long press.
Check nearly identical names, wrapping, absent optional values and long identifiers.

Use an [Object Header](docs/v26-4/components/headers/object-header.md) to confirm identity.
Group [key-value cells](docs/v26-4/components/list-view-cells/key-value-cell.md) around the decision.
Keep the app bar and header visually connected. Avoid duplicate titles or competing status badges.

For native implementation, see the [SDK overview](docs/sdk/overview.md) and Compose examples for [Object Cell](docs/sdk/object-cell.md) and [Object Header](docs/sdk/object-header.md).

## Transition contract

Identify selection by stable record ID. Preserve the active query, order and return position.
On resize, retain the current record, focus and unsaved work. Avoid generating history entries solely for pane changes.
When detail disappears from the results, explain the change and restore a meaningful position.
Handle direct links, removed records and denied access without exposing stale restricted data.
