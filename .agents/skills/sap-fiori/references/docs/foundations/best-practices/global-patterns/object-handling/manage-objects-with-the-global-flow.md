# Complex Objects – Global Flow (Create, Edit)

## Intro

This article describes the global flow for **creating** and **editing items** using standard [message handling](../messaging/messaging.md) and [draft handling](draft-handling.md).

If you need the flow for **deleting items**, see [Delete Objects](delete-objects.md).

**Info:**

- If you are **not using standard draft handling**, show a [data loss warning message](../../../../ui-elements/message-box.md#warning-message) whenever the user leaves the entire create/edit flow or the main page without saving the data. This applies to both backward and forward navigation, for example:

  - Back navigation using a breadcrumb, the shell bar, or browser back
  - Forward navigation from the main page to another app

It does not apply to forward navigation from the main page to a subpage.

- If you implement your **own draft behavior**, use the [decision dialog](draft-handling.md#decision-dialog).
- If the **items contain only a few fields**, you can also use a [dialog](../../../../ui-elements/dialog.md) instead of a subpage. We recommend using the same pattern for creating and editing items.

**Restriction on Message Box**

For technical reasons, an SAP Fiori message box **cannot be displayed with a JavaScript UI5 implementation**. Instead, only a native browser popup can be displayed. Typically, this applies to:

- Navigation away from a page with unsaved data using browser controls, for example, when the user clicks the browser back button to leave an object page in an application without draft handling
- Closing a browser page or tab with unsaved data
- Refreshing a browser page with the browser controls

However, the message box **can be displayed** for the following actions, as described in the SAP Fiori guidelines:

- Navigation between applications
- Navigation away from pages in full or partial edit mode

## Global vs. Local Flow

Complex objects manage items (or subobjects) on subpages. In the global flow, only the main page needs to be saved. This differs from the local flow, where each subpage has to be saved separately. For more information on when to use each flow, see the [flow descriptions with examples](manage-objects.md#complex-objects-nested-pages).

The table below summarizes the main differences between the global and local flows on the UI.

|  | **Global Flow** | **Local Flow** |
|---|---|---|
| **Main object** | Main object must be in edit mode. | Main object can be in display or in edit mode. |
| **Actions in the footer toolbar of the subpage** | • Create item: *Create* and *Discard Draft*<br>• Edit item: *Apply* and *Discard Draft* | • Create item: *Create* and *Discard Draft*<br>• Edit item: *Save* and *Discard Draft* |
| **Message toasts** | No message toasts are displayed after choosing *Create* and *Apply.* Instead, an indicator appears in the items table. | Message toasts are displayed after choosing *Create* and *Save.* |

## Create Items

The steps below describe the global flow for creating items on a subpage. The main page must be in edit mode.

### Full Screen Layout

*Image: Complex objects \- Create items using the global flow*

1. On the main object page, the user chooses *Create* in the toolbar for the items table.\
   An empty subpage appears with the title *New Item Name* (for example, *New Sales Order Item*). The footer toolbar contains *Create* and *Discard Draft* actions*.*
2. After entering all the data, the user chooses *Create*. The standard flow navigates back to the main object page. The new item is highlighted in the items table.\
   Depending on your use case, you have the following alternatives:

   - You can keep the subpage in edit mode. In this case, the title changes to reflect the specific item. For example, *Sales Order Item (10)*.
   - If the user needs to create several items in succession, you can offer the action *Create and Next* in the footer toolbar of the subpage. This opens a new, empty subpage.
3. Choosing *Discard Draft* opens a confirmation popover and the user can opt to discard the item. In this case, the system navigates back to the main object page.

The item is only saved to the database when the user chooses *Save* on the main object page.

**Guideline:**

If you offer *Create and Next* on the subpage, use the following order: *Create and Next*, *Create*, *Discard Draft*. Only emphasize *Create and Next*.

**Hint:**

If you offer a *Create and Next* option, add a comment for translators to indicate what “Next” refers to in your app, for example, "Next sales order item".

### Flexible Column Layout

In the flexible column layout**,** the standard flow is as follows:

- Choosing *Create* on the subpage closes the subpage column. The new item is highlighted in the items table.
- Confirming *Discard Draft* closes the subpage column.
- Choosing *Create and Next* on the subpage opens a new, empty subpage in the subpage column.

## Edit Items

The steps below describe the global flow for editing items on a subpage. The main page must be in edit mode.

### Full Screen Layout

*Image: Complex objects \- Edit Items using the global flow*

*Complex objects \- Edit items using the global flow*

1. From the main object page, the user navigates to the details of an item.\
   The subpage opens in edit mode. The title of the subpage reflects the current item, for example, *Sales Order Item (10)*. The subpage shows a footer toolbar containing the *Apply* action and *Cancel*.
2. After updating all the data, the user chooses *Apply*. The modified item is highlighted in the items table.\
   Depending on your use case, you have the following alternatives:

   - You can keep the subpage in edit mode.
   - If the user needs to edit several items in succession, you can offer the action *Apply and Next* in the footer toolbar of the subpage. This opens the subpage for the next item in edit mode.
   - You can show [up and down arrows](../../../../page-types/floorplans/object-page.md#representation-of-child-pages) for navigating to the previous or next item in edit mode.
3. Choosing *Cancel* opens a [confirmation popover](draft-handling.md) and the user can opt to discard the changes to the item. In this case, the system navigates back to the main object page.

The item is only updated on the database when the user chooses *Save* on the main object page.

**Guideline:**

- If you offer *Apply and Next*, use the following order: *Apply and Next, Apply, Cancel*. Only emphasize *Apply and Next*.
- Use either *Apply and Next* or the up and down arrows, never both.
- Offer *Apply and Next* if users need to change one item after the other. Offer the up and down arrows if the user just needs to change a few items and needs to page through the items quickly to reach those that are relevant.

**Hint:**

If you offer an *Apply and Next* option, add a comment for translators to indicate what “Next” refers to in your app, for example, "Next sales order item".

### Flexible Column Layout

In the [flexible column layout](../../../../page-types/page-layouts/flexible-column-layout.md)**,** the standard flow is as follows:

- Choosing *Apply* on the subpage closes the subpage column. The modified item is highlighted in the items table.
- Confirming *Cancel* closes the column subpage.
- Choosing *Apply and Next* on the subpage opens the next item in edit mode in the subpage column.

## Message Handling

*Image: Global flow \- Message handling*

On the main page, validation is triggered on focus out and when the user selects *Save*. On a subpage, validation is triggered on focus out and when the user selects *Add* or *Apply*.

If errors occur, a [message popover](../../../../ui-elements/message-popover.md) appears:

- On the **main page**, the message popover displays errors coming from the main page and error summaries coming from all related subpages. To help the user find the item and solve the issue, an indicator in the line item of the table shows which subpage contains errors. In addition, the errors in the message popover are grouped by page, tab, and section. For more information about how error messages are grouped, see [message popover components](../../../../ui-elements/message-popover.md#components).
- On a **subpage**, validation only applies for the current subpage. The message popover lists only errors related to this subpage.

For more information about messaging, see [message handling](../messaging/messaging.md).

## Related Links

#### Elements and Controls

- [Object Handling (Create, Edit, Delete)](manage-objects.md) (guidelines)
- [Form](../../../../ui-elements/form.md) (guidelines)
