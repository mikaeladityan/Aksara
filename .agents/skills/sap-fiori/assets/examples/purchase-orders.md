# Purchase orders with the sap-fiori skill

[Open the example](list-report.html) from a local web server, or build a single HTML file from the repository root with `node scripts/inline-kit.mjs assets/examples/list-report.html --out purchase-orders.html`.

## Task and data

The Procurement example signs in Dewi Lestari and supplies eight purchase orders. She can find an order without knowing its ID, inspect its supplier, order date, net amount in IDR and status, and return to the same filtered list. She can also create an order, open the result and delete a selected set after confirmation. Export includes only the filtered rows. All changes in this example last until reload.

The existing example exposes Create and Delete to this one identity. It contains no grant service, approver identity, approval transition or supplier master. The example draws supplier choices from its initial fixtures. It assumes a whole, nonnegative IDR amount and an initial Pending Approval status for creation. A successful creation does not route work to a real approver. A backend contract establishing different rules would replace these assumptions.

## Pattern decisions

| Choice | Evidence and tradeoff | When to revisit |
| --- | --- | --- |
| Horizon with SAP-icons-v5 | The [sap-fiori skill](../../SKILL.md) uses the [Horizon visual foundations](../../references/visual-foundations.md#themes). The example reuses its components, icons and automatic light, dark and high contrast settings. | Revisit the theme if the host application requires a different theme. |
| [List Report](../../references/docs/page-types/floorplans/list-report-floorplan-sap-fiori-element.md#when-to-use) | Search, status and date filters describe a lookup across suppliers. Opening one result adds a navigation step and preserves the query for the return trip. | Choose a [Worklist](../../references/docs/page-types/floorplans/work-list.md#when-to-use) if an assigned queue makes processing items in sequence the primary job. |
| [Create dialog](../../references/docs/foundations/best-practices/global-patterns/object-handling/manage-objects.md) | Three input fields fit in one dialog. ID and initial status are assigned when the order is created. The data loss prompt protects entries on Cancel or Escape. | Line items, conditional steps or separate editable sections would warrant a full create page. |
| [Dynamic Page](../../references/docs/page-types/floorplans/object-page.md#when-to-use) for detail | The fixture has a single read-only group and no editable header. A separate view gives each order a link and supports browser Back and Forward. | An Object Page with section navigation becomes useful if the order gains items, delivery history or other groups. |

## Responsive behavior

The example uses [one responsive flow](../../references/web/responsive.md). On desktop the Filter Bar updates the list directly. Tablet and phone use the same Filters button with pending choices in a modal on tablet and a full-screen dialog on phone. On both sizes each [object cell](../../references/mobile/docs/v26-4/components/list-view-cells/object-cell.md#usage) presents the order ID, supplier, amount and status as a detail link with a separate selection checkbox. The date remains available in detail. Use a comparison table when the task requires aligned values across orders. All layouts share the same selection, active query and draft. On a switch to desktop the filter trigger hands focus to Search or the collapsed header toggle.

## Verifying the workflow

Filter for Aroma Nusantara and Pending Approval. The single result is order 4500012310, dated 20 Nov 2026, for 7,420,000 IDR. Open it and return using the breadcrumb or browser Back. The same order and filters should remain visible.

Create an order with an existing supplier, a date and 125,000 IDR. Check required fields and a malformed amount first. Use Escape or Cancel to keep or discard edits. Successful creation shows the assigned number and status in detail. Returning preserves the previous query even if the new order falls outside it. New order detail addresses are unique within and across demo sessions. An expired address offers a return to the list.

To exercise rejected writes in a browser fixture, set `window.purchaseOrderDemoNextResponse = "reject"` immediately before submitting Create or confirming Delete. A rejection keeps the entries or selection. Set the one-use switch to `"lost"` to apply the operation and lose its reply. Check Status looks up the original operation and the UI displays its result once. The service and lookup are simulated in memory. Authentication, durable storage and multi-user handoff require a real service.

Run the browser walks from the repository root with Chrome installed.

```sh
node scripts/inspect.mjs assets/examples/list-report.html --walk assets/examples/walks/orders.json
node scripts/inspect.mjs assets/examples/list-report.html --walk assets/examples/walks/orders.json --keyboard
node scripts/inspect.mjs assets/examples/list-report.html --walk assets/examples/walks/orders-mobile.json --widths 390 --label phone
node scripts/inspect.mjs assets/examples/list-report.html --walk assets/examples/walks/orders-responsive.json --label resize
node scripts/inspect.mjs assets/examples/list-report.html --walk assets/examples/walks/orders-recovery.json --label recovery
```

The walks enter native dates and select values programmatically. They do not exercise every operating system's picker UI.
