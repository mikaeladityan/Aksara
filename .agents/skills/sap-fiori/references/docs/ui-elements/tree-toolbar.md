# Tree Toolbar

The tree toolbar always appears above a tree or tree table.

## Intro

The tree toolbar always appears above a [tree](tree.md) or [tree table](tree-table.md). The control is used for key [actions](../foundations/best-practices/global-patterns/action-placement.md) that impact the entire tree.

## Usage

### Use the tree toolbar if:

- There are multiple objects on your [page](../page-types/page-layouts/dynamic-page-layout.md) and you need to edit only a single tree.
- You want to show [actions](../foundations/best-practices/global-patterns/action-placement.md) as close to their corresponding controls as possible.
- You need a [title](title.md) for your tree.

### Don’t use the tree toolbar if:

- You are using single selection and only one or two actions. In this case, place the actions on each line.

## Responsiveness

To enable responsiveness, use the [overflow toolbar](toolbar-overview.md) control. For more information, see [Toolbar Overview – Responsiveness](toolbar-overview.md#responsiveness).

## Components

The tree toolbar can contain several components, including a [title](title.md) and several types of [button](button.md). Actions are grouped by the following [action types](../foundations/best-practices/global-patterns/action-placement.md):

- Finalizing actions, such as *Save* or *Cancel*. Finalizing actions are app-specific, and are used only if the tree is editable.
- Business actions, such as *Edit* or *Create*. Business actions can be app-specific or general object management actions. They also include actions for organizing the tree.
- Actions for managing the content, such as *Sort* or *Filter*. These settings are also known as “view settings”.
- Actions for managing the layout, such as *Maximize* or *Minimize*.
- Generic actions, such as *Export to Spreadsheet*.

Between the groups, add a separator line.

The following content can be part of the tree toolbar. Use only the content your users really need. For the remaining content, keep the order shown below:

- [Title](title.md)
- [Variant management](variant-management.md) or content switch (for example, as used to [switch between multiple views in a list report](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md#general-layout))
- *[Search](search.md)*
- Finalizing actions:

  - *Save*
  - *Cancel*
- Business actions: Use this action type for app-specific actions. The order of the business actions is not “fixed”. Place the most important action first, followed by the second most important action, and so on. Try to keep *Create/Add*, *Edit*, and *Delete/Remove* together, but only if this is meaningful in your app. This group contains:

  - App-specific business actions
  - Actions for object management

    - *Create* (for new items) or *Add* (for existing items)
    - *Edit*
    - *Delete* (if the object itself is deleted) or *Remove* (if the reference to an item is removed)
- Actions for organizing the tree:

  - *Cut*
  - *Copy*
  - *Paste* and / or *Paste from Spreadsheet*
  - *Move Up / Move Down*
- Actions for content management (view settings):

  - *Collapse All* / *Expand All*
  - *Sort*
  - *Filter*
  - *Group*
  - *Column Settings*
- Generic actions:

  - *[Export to Spreadsheet](export-to-spreadsheet.md)*
  - *Print*
- Actions for managing the layout:

  - *Maximize* / *Minimize*
- View switch (for example, to [switch between tree and chart view](chart-toolbar.md#view-switch-generic))
- *Overflow*

*All mentioned components in the correct order*

## Behavior and Interaction

### Title

A [title](title.md) provides a short, meaningful summary of the content, mostly in a single word. To display a title, use the title control.

In addition, the title can be followed by an item counter (the number of items in parentheses).

Use a title if you need the table toolbar, and if the title of the [table](../foundations/best-practices/ui-elements/tables/table-overview.md) is not indicated in the surrounding area. To avoid repeating text, you can use a generic text for the table title, such as *Items*. Note that the title is truncated if there is not enough space.

*Image: Title with item counter in the tree toolbar*

### Variant Management

In trees, a variant stores all the settings that define the table view, such as the column layout, column visibility, sorting, filter settings, and grouping. The [variant management control](variant-management.md) enables users to load, save, and change variants. In most cases, variant management replaces the title.

*Image: Variant management in the tree toolbar*

### Title and Variant Management

If you need both a [title](title.md) and [variant management](variant-management.md), place the variant management control directly after the title. Use a separator between the title and variant management.

However, since displaying both the title and variant often results in truncated texts, this pattern is not recommended.

*Image: Title with variant management*

### Content Switch

To switch between different predefined views, use a [select](select.md) control or a [segmented button](button.md). The content switch replaces the [title](title.md) and the [variant management](variant-management.md) control. In the rare case that the content switch is shown together with a title, the content switch follows the title.

A predefined view contains settings for sorting, filtering, grouping, column layout, and column visibility. However, in most cases, the content switch is just used for different filter settings like *All*, *Mine*, and *Others*. In this case, make sure that the content switch doesn’t interfere with other filter settings. For example, remove the corresponding filter from the [filter bar](filter-bar.md). If possible, include an item counter per view.

Another common pattern for content switches are views like *By X*, and *By Y,* which are usually defined using group settings.

Use the segmented button and the select control as follows:

- For a limited set of views (2-3), use the segmented button for desktop and tablet devices. Replace it with a select control if there is not enough screen space.
- If the number of views can change or is larger than 3, use the select control.

For more information, see [multiple views](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md#content-area) for list reports.

*Image: Segmented button with a counter*

*Image: Segmented text button to switch content*

*Image: Select control to switch content*

### Search

For trees with a large number of items, consider adding a [search field](search.md). Use a search field only if there is no other way to search within the tree (for example, if there is no additional [filter bar](filter-bar.md)).

Place the search field on the right side of the toolbar. Since the search field cannot be moved into the overflow menu, always provide a minimum width.

Ideally, search for results in all columns. As a minimum, search in all currently visible columns.

For more information, see [Search](search.md).

*Image: Search in the tree toolbar*

### App-Specific Business Actions

If needed, you can define your own actions for the app. In this case, use text-only [buttons](button.md) with a short, unambiguous text for the action that the button performs. A [button text](../foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md) is usually a single-word verb (for example, *Share)*. Note that text strings can be longer in other languages.

*Tree toolbar with app-specific buttons*

*Image: Tree toolbar with app-specific buttons*

### Create / Add

Use a text [button](button.md) for *Create* or *Add* actions. If the *Create* or *Add* action is a main function, never move it into the overflow.

Insert the new item at the following position:

- If a single node is selected, insert it as a child item to this node
- If a single leaf is selected, insert it as a sibling to this leaf (within the same node)
- If no item is selected, insert it into the visible “root” node

If multiple items are selected, disable the *Create* / *Add* button.

More information: [Object Handling (Create, Edit, Delete)](../foundations/best-practices/global-patterns/object-handling/manage-objects.md)

*Tree toolbar with 'Create' button*

*Image: Tree toolbar with 'Create' button*

*Image: Tree toolbar with 'Add' button*

### Edit

There are several options for editing a tree:

#### Edit a Single Item

To allow the user to edit a single item, show an icon-only *Edit* button at the end of the item (depending on the tree control, use sap.m.TreeItemBase, property: type, value: sap.m.ListType.Detail or sap.m.ListType.DetailAndActive; or row actions). The user can click the button to trigger the edit event. Use this event to make the item editable.

*Image: Editing a single item*

#### Mass Editing

See: [Object Handling \- Mass Edit](../foundations/best-practices/global-patterns/object-handling/mass-editing.md)

#### Edit the Whole Tree

To let the user edit a whole tree, use a text-only *Edit* button. When the user triggers the edit action, switch the table to edit mode. In edit mode, don’t show the *Edit* button and add the finalizing actions *Save* and *Cancel* instead. Remove any actions that are meaningless in edit mode. Keep the view settings available.

More information: [Object Handling (Create, Edit, Delete)](search.md)

*Image: Tree toolbar in display mode with 'Edit' as the most important action*

*Image: Tree toolbar in edit mode*

### Delete / Remove

Use a text button for *Delete* or *Remove* actions. In most cases, *Delete* is used together with *Create*, while *Remove* is used together with *Add.*

If the *Delete* or *Remove* action is a main function, never move it into the overflow.

More information: [Object Handling (Create, Edit, Delete)](search.md)

*Image: Tree toolbar with 'Delete' button*

*Image: Tree toolbar with 'Remove' button*

### Cut, Copy, Paste

Use icon-only buttons for *Cut* and for *Copy*. Offer these actions if the tree structure is editable. Always pair them with drag and drop.

For *Paste*, use either an icon-only button or an icon-only [menu button](button.md). In the menu, offer:

- *Paste*: to paste cut/copied rows
- *Paste from Spreadsheet*: to create new rows with data from the clipboard. Since the clipboard can’t be accessed directly, use this button to show a hint on how to paste via shortcut (**Ctrl\+V**) or browser context menu.

When pasting, insert the item(s) in the following position:

- If a single node is selected, insert it as a child item to this node
- If a single leaf is selected, insert it as a sibling to this leaf (within the same node)
- If no item is selected, insert it into the visible “root” node

*Image: Tree toolbar with 'Cut' button, 'Copy' button, and 'Paste' menu button*

### Move Up, Move Down

These actions are enabled after the user has selected the item or items to move, and when the actions make sense for the item or items. For example, when the selected item is the first in the table, only the *Move Down* action is enabled. When table items precede and follow the selected one, both *Move Up* and *Move Down* are enabled.

### Collapse All, Expand All

Use icon-only [buttons](button.md) for *Collapse All* and *Expand All.*

When none of the table items are selected:

- *Collapse All* closes all nodes up to the visible root level: only items on the first visible level are shown.
- *Expand All* opens all nodes down to the lowest level: all items are visible.

*Tree toolbar with 'Collapse All' and 'Expand All' buttons*

*Image: Tree toolbar with 'Collapse All' and 'Expand All' buttons*

**Hint:**

To implement the *Expand All* option *,* use the expandToLevel method and define a very high number of expendable levels. Bear in mind that expanding every single level takes time, which can have an adverse effect on performance if you are working with deep trees. Weigh this up very carefully before offering *Expand All* for deep trees.

### Sort, Filter, Group

When the user chooses one of these actions, open the [view settings dialog](view-settings-dialog.md) or the [P13n Dialog](p13n-dialog-popup.md) with only the corresponding settings.

- If sorting, filtering, and/or grouping is a common use case in your app, offer one, two, or all three of the corresponding features. Don’t provide these features if the tree is expected to have only a small number of entries (up to 20 in most cases).
- If filtering is a main use case, don’t offer filtering on the tree toolbar; use the [filter bar](filter-bar.md) instead.

Only use the view settings you really need. For example, don’t offer grouping if it doesn’t support your use case.

Ensure a consistent user experience. When a user reopens the app and [variant management](variant-management.md) is not used, show the tree with the same view settings last defined by this user.

For more information, see [Table Personalization](../foundations/best-practices/ui-elements/tables/overview-table-personalization.md).

*Image: Triggers for the different view settings (sort, filter, and group)*

### Column Settings

Use the [table personalization dialog](table-personalization-dialog.md) or the [P13n Dialog](p13n-dialog-popup.md) for adding, removing, and rearranging columns.

Offer column settings if you need more columns than those that fit on a tablet screen (which is usually five) to fulfill 80% of your main use cases.

Ensure a consistent user experience. When a user reopens the app and if [variant management](variant-management.md) is not used, show the tree with the same column settings last defined by this user.

For more information, see [Table Personalization](../foundations/best-practices/ui-elements/tables/overview-table-personalization.md).

*Image: Tree toolbar with 'Column Settings' button*

### Export to Spreadsheet

The [Export to Spreadsheet](export-to-spreadsheet.md) action allows the user to export table rows. It is represented by an icon-only [menu button](button.md).

*Tree toolbar with the 'Export to Spreadsheet' menu button*

*Image: Tree toolbar with the 'Export to Spreadsheet' menu button*

### Print

The action for printing tree items is represented by an icon-only [button](button.md).

*Tree toolbar with 'Print' button*

*Image: Tree toolbar with 'Print' button*

### Maximize / Minimize

Use an icon-only [button](button.md) for *Maximize* or *Minimize*. Offer the *Maximize* button to open the same tree sized to fit the full screen. When maximized, offer the *Minimize* button to go back to the standard view.

### View Switch

View switches are right-aligned in the toolbar and allow the user to switch between different [chart](chart.md) types and different controls for displaying items (for example [list](list-overview.md), [grid list](grid-list.md), [tree](tree.md), [tree table](tree-table.md)). Provide the view switch if a chart relies on subtle color differences or gradients of color. In these cases, users with visual impairments can switch to the tree view.

Switches are optional: they don’t have to be provided if there is no need to switch between different charts or trees.

Define the number of chart types and switches with care. Offer only chart types that help to visualize the respective data and that best assist the user. Ideally, offer no more than three types of visualization.

The sequence of chart type switches is not fixed. Sort them in order of importance.

The chart type currently in use is highlighted. To show this, use a [segmented button](button.md) with icons.

For more information about the icons and the chart types they represent, see [Chart Toolbar](chart-toolbar.md).

### Overflow

More information: [Toolbar Overview – Overflow](toolbar-overview.md#overflow-generic).

## Styles

On the tree toolbar, use the following button styles:

- If the single primary action for the whole page is on the tree toolbar, use the emphasized button style.
- if the single primary action for the whole page is not on the tree toolbar, you can still highlight the most important button by using the ghost button style.
- For secondary actions and negative path actions, use the transparent button style.
- For split buttons and menu buttons, use the transparent button style.
- Don’t use semantic button styles on the tree toolbar.

For more information, see [Button](button.md) and [Action Placement](../foundations/best-practices/global-patterns/action-placement.md).

## Guidelines

To indicate if an action can be applied to the current selection:

- Enable the action if it always works, regardless of whether or not items are selected.
- Enable the action if it can be applied to all selected items.
- Enable the action if it can be applied to some of the selected items. If the action is triggered, show a [message](message-box.md) that informs the user how many items are affected. Let the user choose whether to apply the action anyway or cancel it.
- Only disable the action if it can be applied to none of the selected items.

For more information, see [UI Element States](../foundations/best-practices/ui-elements/ui-element-states.md).

*Image: Message for an action that applies to a part of a selection*

If the items are still available after the action was applied, keep them selected.

For further guidelines, see [Toolbar Overview – Guidelines](toolbar-overview.md#guidelines).

## Resources

#### Elements and Controls

- [Action Placement](../foundations/best-practices/global-patterns/action-placement.md) (guidelines)
- [Button](button.md) (guidelines)
