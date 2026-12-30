# Table Features

**Info:**

No longer maintained, this article reflects the SAPUI5 version 1.136 release of SAP Fiori Elements for OData V2 and SAP Fiori Elements for OData V4.

To explore the design capabilities of SAP Fiori elements for OData V4 and the various options for the building blocks, and to experiment with their behavior – both standalone and when used in standard floorplans or custom pages, see: the SAP Fiori Development Portal.

## Intro

The SAP Fiori elements templates support the features and settings for a table detailed below.

For design information see the table guidelines, starting with [Table Overview](../../../../foundations/best-practices/ui-elements/tables/table-overview.md), and the links within this article.

## Feature Availability

| **Table Settings** | **Availability** |
|---|---|
| Column Header Labels | You set these. |
| Asterisk in Labels for Mandatory Fields | In the object page, by default, a red asterisk (*) displays in the column header label for mandatory table fields with SAP Fiori elements for OData V4. |
| Tooltips on Column Headers | Default |
| Clear All | The *Clear All* checkbox is displayed by default in both the list report and object page when the selection of multiple rows is enabled for:<br>• Grid tables<br>• Analytical tables<br>• Tree tables<br>You can change the default. |
| Select All | The *Select All* checkbox is displayed by default when the selection of multiple rows is enabled for a responsive table.<br>You can change the default. |
| Sticky Column Header Behavior | Default, you can turn it off. |
| Column Width | The default width depends on the column contents. You can change it. |
| Column Importance | In a responsive table, by default, all columns have an importance of none, **except** for list report columns for key fields. These have high importance.<br>You can change the level of importance. |
| Freezing Columns | Available in analytical tables, grid tables, and tree tables for the number of columns that you decide. |
| Labels for Multiple Fields in a Column | Available in responsive tables with SAP Fiori elements for OData V4 |
| Ascending Sort Order on a Column | Default, you can change it. |
| Quick Sort on a Column | Available |
| Grouping | Available in responsive and analytical tables, not in grid tables |
| Filters on Aggregation | Available in analytical tables with SAP Fiori elements for OData V4.<br>You can set filters on aggregated measures. |
| Number of Table Rows Displayed at Once | Work with the development team to find the **best compromise** between optimal user experience and optimal technical performance. |
| No Data Found Message | By default:<br>• An illustrated message with generic placeholder text is displayed with SAP Fiori elements for OData V4. You can add an action to it. You can change it to a text-only message, as required.<br>• Generic placeholder text is displayed with SAP Fiori Elements for OData V2<br>Replace the generic text with text that’s meaningful to the user. |
| Message Strip above the Table | You can display a custom message above the table in the:<br>• List report, object page, and analytical page with SAP Fiori elements for OData V2<br>• List report with SAP Fiori elements for OData V4<br>In the object page, by default, a message strip is displayed when there are errors in the table.<br>When there are multiple messages, the one with the highest severity is displayed. |
| Generic Context Menu | Activated by default for all table types in the list report, object page, and analytical list report. It cannot be deactivated. |
| Tree Table Context Menu | Default with SAP Fiori elements for OData V4 |
| Order of Nodes in the Tree Table | With SAP Fiori elements for OData V4, by default, the tree table always displays a newly created node as the first in the table or as the first child below its parent node, even when a sort or a filter is applied to the table.<br>You can change the default. |
| **List Report and Analytical Page Only** | **Availability** |
| Number of Table Levels Expanded at Initial Load | Default, you can change the number for the tree table and analytical table. |
| **List Report Only** | **Availability** |
| Copy | Available |
| **Object Page Only** | **Availability** |
| Message Strip for Rows with Errors | Default |
| Rows Displayed in a Grid Table | Depends on the table height, which adjusts to the available onscreen space for an object page with:<br>• Anchor bar navigation and a single section that contains only a grid table<br>• Tab bar navigation and a current tab that contains only a grid table |

## Table Settings

### Tooltips on Column Headers

On desktop applications, all table columns display tooltips, based on the text in:

- Common.QuickInfo, when it’s visible
- The column label, in all other cases

Tooltips are available only in desktop applications because users must hover their mouse on the column header to see them.

### Clear All / Select All

When the [selection of multiple rows](table-rows-sap-fiori-elements-2.md#item-selection) is enabled for a table in the list report and object page, the *Clear All* :icon-clear-all checkbox is displayed by default in the selection column header for all tables, but the responsive table. You can change the default.

**Info:**

To select a range of items when the *Clear All* :icon-clear-all checkbox is displayed, users can select an item, press **Shift**, and select others.

| **Table Type** | **Selection Default** | **Users Can Select** |
|---|---|---|
| Grid table<br>Analytical table<br>Tree table | *Clear All* | Up to 200 rows by default<br>We recommend you consult the application development team on how changes to the limit would impact performance. |
| Responsive table | *Select All* | All the rows displayed on the interface, **not all the rows in the table**.<br>A message informs users that “Only the first *n* of the items you selected were added to the selection,” where “*n*” equals the number of items loaded on the interface. |

**Warning:**

For grid tables, analytical tables, and tree tables, changing the default *Clear All* :icon-clear-all checkbox to the *Select All* :icon-border checkbox can lead to performance issues because *Select All* :icon-border loads all the table rows to the frontend.

Always ask the application development team about the impact on performance before you consider such a change.

**Guideline:**

When the object page is in tab bar mode, we recommend enabling the *Clear All* :icon-clear-all when the selection of multiple rows is enabled.

### Column Width

The default column width varies according to the column contents:

- Text: can range from 3 to 20 rem
- Image: 5 rem
- Rating or progress indicator: 6.875 rem
- Chart: 20 rem

You can change the width.

You can also ask the application developers to ensure the column width takes into account the contents of both the column and the column header.

**Hint:**

For more information, refer the development team to Setting the Default Column Width.

### Column Importance in Responsive Tables

By default:

- Key fields have high importance in list reports.
- Other columns have the importance of none and are handled like columns assigned medium importance.

You can change the level of importance.

The importance assigned to a column determines whether or not the table displays its values onscreen when screen space is limited:

- The values from high importance columns are always displayed onscreen — as columns or in the pop-in area, depending on the screen size.
- The values in columns with low importance are first to be hidden.

When at least one column is hidden, the table toolbar displays the *Show Details* button so users can view the previously hidden columns in the table [pop-in area](../../../../ui-elements/responsive-table.md#responsiveness). After the user clicks *Show Details* to display the column, the action changes to *Hide Details*.

You can also assign an importance to custom columns.

For more information, see:

- [Responsiveness](../../../../ui-elements/responsive-table.md#responsiveness)
- [Auto Popin Mode](../../../../ui-elements/responsive-table.md#auto-pop-in-mode)

### Freezing Columns

You can freeze the first columns of an analytical table, grid table, or tree table so that they always remain visible when the users scroll the table horizontally. You specify the number of columns.

**Hint:**

For more information, refer application developers to Tables.

### Labels for Multiple Fields in a Column

By default, with SAP Fiori elements for OData V4, when a column contains a field group with more than one field, the labels for those fields are not displayed.

You can enable the display of a label for each field. The field group label then is displayed as the column title in the header.

### Sort Order

By default, the sort order for a column is ascending.

You can:

- Set the default sort order to descending.
- Define other, customized sort orders.

For more information, see the sort guidelines according to table type:

- [Responsive Table](../../../../ui-elements/responsive-table.md)
- [Analytical Table](../../../../ui-elements/analytical-table-alv.md)
- [Grid Table](../../../../ui-elements/grid-table.md)
- [Tree Table](../../../../ui-elements/tree-table.md)

### Quick Sort on a Column

Available for any sortable column.

When a column contains a combination of fields, such an ID and a description or a field group, the users can specify a sort and sort order for each field in the column with the quick sort.

### Number of Table Rows Displayed at Once

#### Responsive Table

By default, a responsive table loads the following number of rows at once:

- 20 rows in a list report
- 10 rows in an object page with multiple sections
- 20 rows in an object page that includes one section and one subsection

When more rows exist, the users can click the *More* button at the end of the table to view additional rows.

With SAP Fiori elements for OData V2, you can change the default number.

#### Tree Table, Analytical Table, and Grid Table

By default, when the object page has the default anchor bar navigation or when an object page section contains controls besides the table:

- A tree table or an analytical table displays 10 rows
- A grid table displays 5 rows

When more rows exist, the users can scroll to display them.

With SAP Fiori elements for OData V4, the default number of rows can be changed.

**Guideline:**

Use icon tab bar navigation when you use the grid table because the anchor bar navigation results in the display of two scroll bars – one for the object page and one for the grid table.

##### Row Display on Scroll

To optimize the display of rows as the users scroll, the grid table, analytical table, and tree table preload a default of 300 table rows from the backend. The application developer can change the default number as required for the use case.

**Guideline:**

Work with the development team to find the best compromise between optimal user experience and optimal technical performance.

### Grouping

Grouping is available in responsive and analytical tables.

You can define the format of the grouping headers.

For more information, see:

- Analytical Table: [Group](../../../../ui-elements/analytical-table-alv.md#group)
- Responsive Table: [Group](../../../../ui-elements/responsive-table.md#group)

### No Data Found Message

By default:

- An [illustrated message](../../../../ui-elements/illustrated-message.md) with generic text is displayed with SAP Fiori elements for OData V4. You can add an action to the illustrated message or you can replace it with a text-only message.
- Generic placeholder text is displayed with SAP Fiori Elements for OData V2.

**Guideline:**

Replace the placeholder text with text that’s meaningful to the user.

For more information, see: [Replacing Placeholder Text](../replacing-placeholder-text.md)

### Generic Context Menu

For desktop and mobile applications, a generic context menu is activated and cannot be deactivated for all table types in the list report, object page, and analytical page.

The generic context menu generally behaves like the standard context menu described in the corresponding table articles, linked below.

The context of the generic context menu can be either a single row or multiple selected rows.

*Single row context \- a non-selected row is the "click target" so the context menu applies to the non-selected row*

*Image: Single row context \- a non-selected row is the*

*Multiple row context \- one or more selected rows are the "click target " so the context menu applies to all the selected rows*

*Image: Multiple row context \- one or more selected rows are the*

#### Actions

The following actions are always available on the generic context menu:

- All toolbar actions that become active only after the selection of rows. Developers call them “bounded toolbar actions” or “context-dependent actions.”
- The “open in new tab or window” action. It allows up to 10 items to be opened in separate tabs or windows, depending on the user’s browser settings. As for the standard context menu, if a control inside a row is the “click target”, and that control also provides a context menu, **the control context menu “wins**”.
- *Share to SAP Collaboration Manager* when SAP Collaboration Manager is enabled. This item is displayed when the object page is in read only mode or in edit mode for read only columns.

**Info:**

The *Open in New Tab* or *Open in New Window* action **does not display in the context menu** when the table is configured to navigate to an object page in edit mode.

For information on the standard context menu, see:

- [Context Menu (Responsive Table)](../../../../ui-elements/responsive-table.md)
- [Context Menu (Grid Table)](../../../../ui-elements/grid-table.md)
- [Context Menu (Analytical Table)](../../../../ui-elements/analytical-table-alv.md)
- [Context Menu Tree Table](../../../../ui-elements/tree-table.md)

### Tree Table Context Menu

With SAP Fiori elements for OData V4, the context menu for tree tables contains the actions from the generic context menu, and the actions specific to the tree table for example:

- A bounded *Create* action
- *Move Up* and *Move Down* for reordering nodes within the same hierarchical level
- *Expand All* and *Collapse All*
- *Cut* and *Paste*

#### Bounded Create

The bounded *Create* action is active in the context menu for a single container node or leaf node. The new item is created as a child of the selected node.

When multiple items are selected, it is inactive.

A “bounded action” is one that becomes active only after item selection.

#### Move Up, Move Down

The *Move Up* and *Move Down* actions are active in the context menu for a single container node or leaf node, and the action is relevant for the node.

When the action is not relevant, the menu displays it as inactive. For example, in the context menu for the last node in a container node, the *Move Up* action is active and the *Move Down* action is inactive.

The actions aren’t in the context menu when multiple items are selected.

#### Expand All, Collapse All

The *Expand All* and *Collapse All* actions are active in the context menu for a single container node, and the action is relevant to the node’s current state.

- *Collapse All* closes all the nodes it contains.
- *Expand All displays* all the nodes that the selected node contains down to the lowest level of leaf nodes.

The actions are in an inactive state in the context menu for a:

- Single **leaf node**
- Selection of **more than one node**
- Node that is already collapsed or expanded so the action is irrelevant

#### Paste

The paste action behaves differently, depending on the data structure in the backend table.

For a non-hierarchical data structure, when the users paste to a container node or leaf node at level n, the data is pasted as a child or children to the node at level n\+1.

For a hierarchical data structure, when the users paste to:

- A container node at level n, the data is pasted as a child or children to the node at level n\+1,
- A leaf node at level n, the leaf node becomes a container at the same level and the data is pasted as a child or children to the node at level n\+1

### Order of Nodes in the Tree Table

With SAP Fiori elements for OData V4, by default, a newly created node is always displayed first in the table or as the first child below its parent node, even when a sort or a filter is applied to the table. For example, a node created:

- At the root of the table is displayed **first in the table**
- In a container node is displayed **first in the container node**

Instead, you can enable an option to display new nodes in the order that they were created in the table or parent node. For example, a node created:

- At the root of the table is displayed as the **last in the table**
- In a container node is displayed **last in the container node**

This feature allows users to act directly on the table hierarchy — not just its display — when they:

- Create new table elements
- Reorder nodes from the generic context menu, by moving them up or down in the table or in their parent nodes

**Info:**

- With this feature, a message \[strip/toast\] informs the user when the filter criteria applied to a table prevents a new node from being displayed.
- For backend systems on RAP, this feature is unavailable for tree tables in a list report.

**Hint:**

For more information, refer application developers to Tree Tables.

## List Report and Analytical Page Only

### Initial Expansion of Table Levels

By default, on initial load, the following expandable tables are expanded to this number of levels:

- Responsive table: 1 level
- Tree table: 1 level
- Analytical table: 0 levels

You can change the default value for the tree table and analytical tables.

**Hint:**

For more information, refer the development team to Initial Expansion Level for Tables in List Reports \& Analytical List Pages.

### Message Strip for Rows with Errors

When table rows contain errors, a message strip is displayed above the table. It contains a *Filter Items* link that lets users see only the rows with errors. After the users click the link, a *Clear Filter* link replaces it.

## Object Page Only

### Message Strip for Rows with Errors

When table rows contain errors, a message strip is displayed above the table. It contains a *Filter Items* link that lets users see only the rows with errors. After the users click the link, a *Clear Filter* link replaces it.

## Related Links

#### Elements and Controls

- [Table Overview](../../../../foundations/best-practices/ui-elements/tables/table-overview.md) (guidelines)
- [Table Personalization \& Dialogs](../../../../foundations/best-practices/ui-elements/tables/overview-table-personalization.md) (guidelines)
- [List Report Floorplan](../../../../page-types/floorplans/list-report-floorplan-sap-fiori-element.md) (guidelines)
- [Object Page Floorplan](../../../../page-types/floorplans/object-page.md) (guidelines)
