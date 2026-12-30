# Grid Table

A grid table contains a set of data that is structured in rows and columns. It allows users to scroll in both directions and is optimized for handling large numbers of rows and columns.

## Intro

A grid table contains a set of data that is structured in rows and columns. It allows users to scroll in both directions and is optimized for handling large numbers of rows and columns.

## Usage

### Use the grid table if:

- The cell level and the spatial relationship between cells are more important than the line item. Examples include spreadsheet analyses and waterfall charts. Note that a grid table is not fully responsive. It is only available for desktops and tablets, so you will need to take an adaptive approach by offering an additional UI for smartphones.
- You need a table to display large amounts of complex data. The grid table can handle higher volumes more efficiently than the responsive table.

The responsive table can handle around 200 items when data is of average complexity — more items when data is less complex and fewer when data is more complex. If your scenario exceeds these data limits, use the grid table. Factors that influence the exact limit include:

- - The number of loaded rows in the table
  - The number of displayed columns
  - The complexity of the cell content (for example, simple text vs. complex charts)
  - Other elements on the page (for example, multiple pages in a flexible column layout, or several tables/elements with more complex rendering on the page)
  - The browser used
- Comparing items is a major use case. In this case, a grid table might be more appropriate than a responsive table. In the grid table, each cell contains only one data point. In contrast, the responsive table is more flexible regarding line items, including the ability to add more data points per cell and also the pop-in function. Both make comparisons more difficult.
- You’re going to implement inline creation and the sequence in which the items are created is important – the grid table creates new items at the bottom of the table.
- Your use case is for tasks performed on a desktop or tablet device. The grid table is not [fully responsive](grid-table.md#responsiveness).

### Do not use the grid table if:

- You expect users to work with moderate amounts of data. Note that this is about the **data actually loaded** — not the items in the database or the filtered results — which includes the number of items as well as the complexity of the data displayed. In these cases, consider the [responsive table.](responsive-table.md)

Additional use cases where you might need the responsive table include:

- - The focus is on working on line items, not on cells. The **responsive table** is optimized for displaying complete items on all devices, such as file browsing and a list of documents you want to act on, like purchase orders and purchase requisitions.
  - Selecting one or several items is the main use case and details are needed to choose the correct item.
  - Line items are independent of each other and no operation across columns is needed.
  - You want to have only one implementation for all devices. However, make sure you adapt the responsive table design to offer the best solution for the tasks performed on mobile devices. Sometimes, a solution without a table is more useful and usable.
- The main use case is choosing one item from a very small number of items with no additional details. A [select](select.md) or [combo box](combo-box.md) might be more appropriate.
- The main use case is choosing one out of several items with only a few details per item. A [list](list-overview.md) might be more appropriate. Pay attention to the layout of the [list item](list-overview.md) to ensure that it has a pleasant appearance.
- Data needs to be structured in a hierarchical manner. Use a [tree table](tree-table.md) instead. Note that neither the tree table nor the grid table are responsive. You will need to take an adaptive approach by offering an additional UI for smartphones and tablets.
- You need an overview of a large amount of data. In this case, use charts.
- You just need it for layout reasons. In this case, use a layout container such as **HBox** or **VBox**.
- You need read-only or editable field-value pairs. Use a [form](form.md) instead. The grid table is not optimized for form-like input navigation.

## Responsiveness

A grid table is not fully responsive, but available for only desktops and tablets, and it supports touch interactions. For mobile use cases, you need to:​

- Create a new Fiori application with reduced complexity, not an exact match of the desktop application.​
- With the new application, address the most important use cases for users in a mobile context. The responsive controls ([responsive table](responsive-table.md), [list](list-overview.md) or [tree](tree.md),) or a relevant control for your use case (for example a [chart](chart.md) or the [category navigation](responsive-table/category-navigation.md) pattern) may suffice.

Or, you could create a fallback by using a [responsive table](responsive-table.md), but a completely different solution, such as showing [charts](chart-toolbar.md) in a read-only case, might be more appropriate.

*Image: Grid table shown on a desktop*

*Image: Grid table shown on a tablet*

## Layout

1. *Select All* – The *Select All* checkbox selects or deselects all items.
2. Column header – The column header allows the user to resize and rearrange columns. It also provides access to a menu with column-specific commands.
3. Selector cells – The selector cells allow the user to select one or more items.
4. Items – The collection of items, or rows, occupies the main part of the grid table.

*Image: Schematic visualization of the grid table*

## Components

A grid table does not consist of other elements. However, it is common to use a [toolbar](table-bar.md) above the grid table.

The toolbar can contain entry points for the [view settings dialog](view-settings-dialog.md) and the [table personalization](table-personalization-dialog.md) **[dialog](table-personalization-dialog.md)** or for the [p13n dialog](p13n-dialog-popup.md), as well as view switches in the form of a [segmented button](button.md), and [buttons](button.md) for *Add*, *Edit*, and other actions.

## Behavior and Interaction

A grid table is quite restricted in terms of its content.

### Table Level

#### Scroll

A grid table allows horizontal and vertical scrolling (sap.ui.table.Table, property: navigationMode, value: Scrollbar).

You can add any number of line items to the grid table, which uses “lazy loading”.

To prevent adverse side effects when scrolling vertically, all line items must have the same height (sap.ui.table.Table, property: rowHeight).

The grid table is optimized to allow faster scrolling within the first 1000 items.

#### Select

##### Selection Mode

Selection for a grid table depends on the chosen selection mode. The following options are available:

**No selection**: Items cannot be selected. (property: selectionMode = None)

*Image: A non-selection grid table*

**Single selection**: One item in the grid table can be selected. A row selector column is shown. (property: selectionMode = Single)

*Image: A single-selection grid table*

**Multiple selection**: One or more items can be selected. The grid table provides a column with checkboxes on the left-hand side. Clicking a checkbox toggles the state of the corresponding row from deselected to selected and back. The **Shift** key can be used to select a range.

For multiple selection, you can choose between two variants.

- Multi-toggle mode (property: selectionMode = MultiToggle)
- Multi-selection plug-in (sap.ui.table.plugins.MultiSelectionPlugin)

These variants behave differently when the user selects more items than are currently loaded in the front end.

*Image: A multiselection grid table*

*A multi-selection grid table*

*Image: Using the multi-selection plug-in with a limit*

#### Multi-toggle

In multi-toggle mode, you can offer a *Select All* checkbox to the left of the column header (property: enableSelectAll). Selecting this checkbox selects or deselects all items that are currently loaded in the front end (keyboard: **CTRL\+A**). All other items are not selected/deselected. If the application data is stored in the back end, scrolling down further can reveal additional unselected items. The same can happen with range selections if not all items in the selected range have been loaded to the front end.

##### Multi-selection plug-in

If you use this plug-in instead of the multi-toggle selection mode, the behavior for range selection and *Select All* changes:

- By default, a dedicated *Deselect All* button replaces the *Select All* checkbox. There is no default UI element for selecting all items.
- You can set a limit for the number of items that can be selected (sap.ui.table.plugins.MultiSelectionPlugin, property: limit). This limit has the following effect:

  - The range that can be selected using the **Shift** key is limited to the specified number of items (default = 200). The table automatically scrolls back to the last selected item and you can display a corresponding message (sap.ui.table.plugins.MultiSelectionPlugin, property: enableNotification). Users can select more items by selecting additional ranges (the specified limit applies each time).
  - If the selection limit is set to 0, a *Select All* checkbox is shown. There is also no limit on the number of items that can be selected in a range. All selected items are loaded, which can lead to performance issues for large data sets. (Keyboard: **CTRL\+A**)
- If selected items are not already available in the front end, they are loaded automatically by the plug-in and set as selected.

**Info:**

When setting a limit for the number of items that can be selected, keep the following boundaries in mind:

- The performance of your service: How many items can be loaded at once in a reasonable time? Does this also apply if an end-user shows all available columns?
- The “minimum limit”: Internally, the grid table loads blocks of items as the user scrolls down. Because this block size (sap.ui.table.Table, property: threshold) is usually also based on the performance of the service, it should be safe to assume that the minimum selection limit is twice this size. In this case, loading the data would take as long as scrolling down and loading exactly one more block. Nevertheless, we recommend using larger limits if your service allows.

##### Selection Behavior

An item can be selected in different ways, depending on the configuration of the grid table (sap.ui.table.Table, property: selectionBehavior):

- *Row*: An item is selected by clicking the checkbox or the row. Use this option for multi-selection grid tables if clicking a row or a cell is not used for anything else.
- *RowSelector*: An item is selected only by clicking the checkbox in the selector cell. Use this option if clicking the row (or a cell inside the row) is used for something else, such as navigation.
- *RowOnly*: An item is selected only by clicking the row, and not using checkboxes in the selector cells. Use this for single-selection grid tables if clicking a row or a cell is not used for another purpose, such as navigation.

#### Compact, Cozy, and Condensed

Like all SAP Fiori controls, the grid table is shown in compact mode on a desktop and in cozy mode on tablets.

For a desktop, you can also display even more rows on the same screen height by adding the condensed mode in addition to the compact mode. This renders less white space for each item.

Note that the condensed content density has always to be set in addition to compact. Do not use condensed on its own. Do not mix condensed with cozy. Doing so could lead to unpredictable and / or unwanted results, e.g. cozy sized controls in condensed sized containers, missing paddings, etc.

Note that neither compact mode nor condensed mode can be interacted with via touch. Even on a desktop with a touch screen, users will have difficulty selecting rows or using controls inside the cells when using their fingers.

Furthermore, condensed mode is not available for Internet Explorer 9\. If condensed mode is to be used, please provide a fallback.

For more information on cozy and compact modes, see [content density](../foundations/visual/cozy-compact.md).

### Column Header

The column header provides the label for the corresponding column and access to the column header menu.

Columns are resized as follows:

- **Mouse interaction:** The user drags the separator line between two columns (sap.ui.table.Column, property: Resizable). Double-clicking the line optimizes the column according to the length of the currently visible data and the label of the column header (sap.ui.table.Column, property: Autoresizable).
- **Touch interaction:** The user taps the column header to reveal two buttons – one to show the column header menu, and one for resizing. The user drags the latter to resize the column.
- **Keyboard interaction:** The width of the focused column header can be increased via **Shift\+Right** and decreased via **Shift\+Left**.

After resizing a column, the adaptation of the column widths depends on how the column width is set:

- If column widths are set in pixel-based units (px, em, rem), the corresponding column is adapted and the columns that follow are moved accordingly. The width of all other columns is not affected.\
  If all the columns together take up less width than the table control, an empty space is added. In case all columns together take up more width than the table control, a scrollbar appears. (sap.ui.table.Column, property: width)
- If all column widths are set in percentage or “auto”, resizing one column might also lead to the automatic resizing of some or all other columns. The position of the resized column might also be affected. This is done to ensure that the whole table width is used and no white space is added. A scrollbar appears only if all or most of the columns shrink significantly. To avoid the side effect of undersized columns, a minimum width can be set per column. Please be aware that this minimum width is only taken into account if columns are automatically resized. End users are still able to reduce the column width below the provided minimum. (sap.ui.table.Column, properties: width, minWidth)

Columns can be rearranged by dragging the column header to another position (sap.ui.table.Table, property: enableColumnReordering). Keyboard: the focused column header can be moved by one position in the corresponding direction via **Ctrl\+Left** / **Ctrl\+Right**.

*Image: Column header*

*Image: Opening the column header menu on touch devices*

*Image: Fewer columns than space available*

#### Column Header Menu

For each column, a menu can contain the following menu items (sap.ui.table.ColumnMenu, property: visible):

- *Sort Ascending/Descending* (sap.ui.table.Column, property: showSortMenuEntries)
- Free text filter (sap.ui.table.Column, property: showFilterMenuEntries)
- *Freeze* from the first to the last specified column (sap.ui.table.Table, property: enableColumnFreeze)

For each column, the menu can be replaced by an app-specific menu.

*Image: Column header menu*

#### Sort

The column header menu can provide two sort options (sap.ui.table. Column, properties: sortProperty, showSortMenuEntry):

- *Sort Ascending*
- *Sort Descending*

The user selects one of these options to sort the corresponding column accordingly (sap.ui.table. Column, properties: sorted, sortOrder, sortProperty).

*Image: Sort settings in column header menu*

#### Filter

The column header menu can provide a search field for entering free text (sap.ui.table.Column, properties: filterProperty, showFilterMenuEntries).

If the user enters a term in the input field and triggers the search by pressing Enter when the focus is on the filter input field, the grid table is filtered by the corresponding column and value (sap.ui.table.Table, properties: filtered, filterProperty, filterValue, filterOperator, sap.ui.table.Column, property: filterType).

Note that the filter may return zero results, in which case, the table might be empty.

General recommendations for filtering:

- If filtering is a main use case, choose the [filter bar](filter-bar.md) or any other filtering UI over the built-in free text filter.
- Only use the free text filter if filtering is a secondary use case and if the filter bar is too heavy.

*Image: Free text filter in column header menu*

#### Freeze Columns

The column header menu can provide the option to freeze columns (sap.ui.table.Table, property: enableColumnFreeze). Selecting *Freeze* freezes all columns up to the one in which the operation was triggered (sap.ui.table. Table, property: fixedColumnCount).

When *Freeze* is triggered, the menu item changes to *Unfreeze* for the corresponding column.

*Image: Freeze setting in column header menu*

### Line Item Level

A line item contains a set of cells and provides options for selecting the item.

To prevent adverse side effects when scrolling vertically, all line items must have the same height (sap.ui.table.Table, property: rowHeight).

*Image: Line item*

#### Drag and Drop

One or several items can be repositioned within a table or moved to other UI elements using drag and drop operations (sap.ui.table.Table, aggregation: dragDropConfig). While being dragged, the items are shown as ghost elements on the mouse cursor.

Drop targets can be on items, between items, or both (sap.ui.core.dnd.DropPosition). On a drop target, the mouse cursor changes to either a “copy”, “link”, “move”, or “none” cursor. “None” indicates that the dragged item cannot be dropped in the current position (sap.ui.core.dnd.DropEffect).

Drag and drop is only available on supporting browsers.

*Image: Drag and drop*

*Image: Whole item as drop target*

#### Context Menu

You can attach a context menu (sap.m.Menu) to a table. The context menu gives users an alternative way to modify the focused elements by giving them access to context-specific functions.

When opened, the context menu gets the row and column context, except for special columns (such as the selection column) or special rows. Context menus can be implemented for a specific table, row, or cell (not recommended for editable cells).

Context menus are opened by right-clicking (desktop), long press (mobile), the **context menu key**, or **Shift\+F10**.

Be aware that using the context menu overrides the browser context menu, which can no longer be opened.

If a control inside a table is the “click target”, and the control also provides a context menu, the control context menu “wins”.

*Image: Grid table with a context menu*

### Cell Level

A cell provides one data point and can contain one of the following controls:

- [Button](button.md)
- [Checkbox](checkbox.md)
- [Combo box](combo-box.md)
- [Currency](currency.md)
- [Date picker](date-picker.md)
- [Icon](../foundations/visual/iconography/icons.md)
- [Input](input-field.md)
- [Label](label.md)
- [Link](link.md)
- The following micro charts size XS: [Bullet](bullet-micro-chart.md), [comparison](comparison-micro-chart.md), [stacked bar](stacked-bar-micro-chart.md)
- [Multi-combo box](multi-combobox.md)
- [Multi-input field](multiinput.md)
- Object status
- [Progress indicator](progress-indicator.md)
- [Rating Indicator](rating-indicator.md)
- [Select](select.md)
- [Text](text.md)\
  Use only single-line text to keep the same row height. Truncate it if necessary to prevent adverse side effects with vertical scrolling (sap.m.Text, property: wrapping, value: false). Do not wrap.

We recommend against using other controls to prevent issues with alignment, condensed mode, screen reader support, and keyboard support.

*Image: Cell*

## Guidelines

### Data Density vs. Complexity

The grid table can be used to display large amounts of data. Unfortunately, the grid table has a high data density and therefore conveys an immediate feeling of complexity.

Only show tables with a lot of data as a last resort. Try the following instead:

- Break down the data into manageable chunks and allow the user to navigate or drill down between them.
- Use charts with drilldown functionality until the amount of data is more manageable.

Try to avoid horizontal scrolling in the default delivery.

Try to minimize the number of columns, especially if there is a large number of rows.

### Table Title

Implement the table title by using a [title](title.md) control in a [toolbar](table-bar.md).

Use a table title only if the title of the table is not indicated in the surrounding area.

Do not use a table title if it simply repeats text that is already above the table. For example:

- A pricing conditions table is the only control on a tab labeled *Pricing Conditions*.
- A section or subsection on an object page contains only one table.

Use a table title if you need the item count, [table toolbar](table-bar.md), or [variant management](variant-management.md). To avoid repeating text, feel free to use generic text as a table title, such as *Items*.\
Exception: If the surrounding area contains the table title, and both the item count and toolbar can be added to the surrounding area, no additional table title is needed.\
Example: An object page (sub-)section contains only one table. In this case, add the item count and the table toolbar to the (sub-)section header.

If you use a table title, show either a title for the table, with or without [variant management](variant-management.md), or an item count in the following format:

*Items (2,534)*.

The item count in the table title includes all the visible items that a user can reach by scrolling.

Remove the item count in the table title if there are zero items.

**Hint:**

Assistive technologies (such as screen readers) use the title to create a hierarchical site map for faster navigation. In addition, screen readers use the title as the label for the table.

If you don’t use a title (for example, to avoid repetition), make sure that the table is connected to another meaningful on-screen text that can be used as a label for assistive technologies. You can do this using the method addAriaLabelledBy.

### Selection

#### Single Selection

For single-selection list-detail scenarios within the [flexible column layout](../page-types/page-layouts/flexible-column-layout.md), do not show an additional “navigated” indicator.

#### Multiple Selection

- We strongly recommend using the multi-selection plug-in. This ensures that all items selected using *Select All* or as part of a range are included – even if some items were not initially loaded in the front end. This is not the case if you use the multi-toggle option.
- Do not limit the range selection for the multi-selection plug-in unless you have to.

  - If the dataset is small and/or completely available in the front-end, set the limit property to 0 to enable the *Select All* option and allow users to select any range.
  - If you have a large dataset, set a limit on the number of selected items to avoid performance issues. Also bear in mind that some actions won’t be helpful if the dataset is too big (for example, a delete operation on 2 million database entries).
- If you set a limit, also display the corresponding message when the user selects more items at once than the limit allows (sap.ui.table.plugins.MultiSelectionPlugin, property: enableNotification).

**Info:**

When setting a limit for the number of items that can be selected, keep the following boundaries in mind:

- The performance of your service: How many items can be loaded at once in a reasonable time? Does this also apply if an end-user shows all available columns?
- The “minimum limit”: Internally, the grid table loads blocks of items as the user scrolls down. Because this block size is usually also based on the performance of the service, it should be safe to assume that the minimum selection limit is twice this size. In this case, loading the data would take as long as scrolling down and loading exactly one more block. Nevertheless, we recommend using larger limits if your service allows.

- In multiple selection mode (multi toggle), do not show checkboxes in the first data column in the default delivery to avoid confusion.

Don't

*Image: Do not add checkboxes to the first data column in the default delivery*

- Never disable the selection checkbox. If an action can’t be performed on a specific item, inform the user after the corresponding action has been triggered. For more information, see [Enabling/Disabling Actions](../foundations/best-practices/global-patterns/messaging/processing-multiple-items.md#enablingdisabling-actions).

### Loading Data

To indicate that the table is currently loading items, use the busy state. (sap.ui.table.Table, property: busy). Do not show any items or text. As soon as the data is loaded, remove the busy state and show all items.

*Image: Grid table in busy state while loading data*

### Errors and Warnings

To indicate that the table contains items with errors or warnings, show a [message strip](message-strip.md) above the table. On the [message strip](message-strip.md), provide information about errors or warnings. When issues are solved or when new issues appear, update the [message strip](message-strip.md) accordingly.

To indicate an error in a single row, see [Item States](grid-table.md#item-states) below.

For details on displaying errors, warnings, and other messages, see [Message Handling](../foundations/best-practices/global-patterns/messaging/messaging.md).

**Hint:**

The sap.m.plugins.DataStateIndicator displays a message strip above the table, which shows binding-related messages.

*Image: Table containing errors and warnings*

### Columns – Best Practices

Minimize the number of columns. Avoid the need to scroll horizontally in the default delivery.

The grid table assigns the same width to each column by default. It is recommended that you overwrite this default to provide optimal space for your content (sap.ui.table.Column, property: width).

If you define the column width in pixels or rems, resizing a column affects only the width of this specific column. Reducing the browser window size results in a scrollbar. After resizing a column, a scrollbar appears if the width of the table is not enough to show all columns. If the columns use less space than available, white space appears on the right side of the last column.

If you define the column width as a percentage, resizing one column affects the width of several or all columns. Text becomes truncated when the browser window size is reduced. This is done to make sure that all columns together fill the space of the table. A scrollbar appears only in case the automatic change of the column widths is not enough for showing all columns. To avoid the side effect of undersized columns, a minimum width can be set per column. Please be aware that this minimum width is only taken into account if columns are automatically resized. End users are still able to reduce the column width below the provided minimum.

If you define the column width as “auto”, the behavior is the same as for “percentage”. In contrast to percentage, “auto” distributes the columns equally.

To decide on how to set the column width (pixel / rem / em vs. percent / auto), keep the following in mind:

- For tables with only 2 to 3 columns, use pixel-based units. This ensures that on wide screens the values in the columns are not spread over the whole screen, which improves the readability of line items.
- For tables with many columns, where a horizontal scrollbar is usually needed, use pixel-based units. This avoids unintended side effects when resizing columns.
- For all other tables, use whatever fits your case better.

Be cautious with mixing columns with pixel-based and percentage-based widths. While this can be helpful in some cases, it could also cause even more unexpected side effects when resizing a column. When using percentage-based widths for one or more columns, think of the possibility to not allow end users to resize columns at all.

Optimize the column width for its initial visible content, including the column header texts. If this is not possible (for example, if showing the full texts would result in extremely wide columns), let the texts truncate. End users can change the width of the column to read the full text, as needed.

Maintain a constant column width and avoid adjusting it automatically when the content changes.

Always keep to one line of text. Do not wrap.

Don't

*Image: Don't truncate the initial visible content in the default delivery*

Don't

*Image: Never wrap texts*

### Column Headers – Best Practices

For each column, provide a label in the column header. In the default delivery, do not truncate the column header texts. Only let the text truncate if showing the full text would make the column too wide. Never wrap the text.

### Content Alignment

For alignment of cell content, follow the guidelines below.

Left-align the following: text, IDs, phone numbers, URLs, passwords, and email addresses.

*Image: Left-alignment of text*

Right-align numbers (except IDs).

This ensures comparability of numbers and amounts.

*Image: Right-alignment of numbers*

Right-align amounts with currencies to the cell and align them in terms of their respective decimal points.

This ensures that amounts with different currencies are shown correctly, whether these currencies have 0, 2, or 3 decimals.

For aligning to the decimal point, use the sap.ui.uinified.Currency control.

*Image: Alignment to decimal point*

Right-align dates and times.

This ensures comparability for most formats and locales.

*Image: Right-alignment of dates*

Left-align status information.

*Image: Left-align status information*

Center-align icons.

Left-align micro charts.

*Image: XS micro charts in condensed mode*

### Content Formatting

#### Locale Settings

Be locale-aware: show dates, times, numbers, and so on in the format corresponding to the user’s locale settings.

#### Key Identifier

Use a bold label or an emphasized link as the key identifier of an item. In the default delivery, show the key identifier in the first column.

*Image: Emphasized link*

For strings with IDs, show the ID together with the corresponding description whenever possible. Description fields are hidden by default, so the dialog remains clear, and key users can switch among ID only, description only, or a combined display at any time. Use a text arrangement if the metadata supports it, ensuring consistent sorting, filtering, and grouping. Only use separate ID and description columns if no text arrangement can be provided because the user cannot combine them later.

*Image: Text and ID in two columns – Allows users to sort and filter both separately*

*Text and ID in two columns*

*Image: If displayed as a link, use only the text as the link, not the ID*

*Image: Text and ID in one column – Sorting and filtering is available for either the text or the ID, but not for both*

*Image: Text and ID in one column \- If displaying a link, show the whole string as the link (text and ID)*

#### Truncation

Avoid truncation of typical content in the default delivery (sap.ui.table.Column, property: width). However, since the columns are resizable, do not worry too much if truncation occurs as columns can still be enlarged if necessary.

To prevent adverse side effects when scrolling vertically, all line items must also have the same height. If you need to decide between truncation and different row heights, choose truncation. Do not wrap.

*Image: Optimize column width for typical content, not all content*

#### Number of Links

Are there too many links? Use subtle links to avoid a wall of links. Standard links are also emphasized more if they are surrounded by subtle links.

*Image: Emphasized links, links, subtle links, and text*

#### Missing Value

If there is no value for a cell, leave it blank. Do not display text as *N/A*.

*Image: Leave empty fields blank*

#### Numbering Items

In terms of numbering items:

- If the item number is more like an ID with regard to its description, use ID formatting as described above.
- In all other cases, use a separate column for the item number.

*Image: Add a separate column for the item number*

#### Status

For status information, use semantic colors on the foreground elements.

For status information on text, use an [object status](object-display-elements.md).

*Image: Semantic colors on text*

#### Micro Charts

Use only the following micro charts: [Bullet](bullet-micro-chart.md), [comparison](comparison-micro-chart.md), [stacked bar](stacked-bar-micro-chart.md). When using micro charts, use them in size XS.

*Image: Micro charts in a grid table*

#### Empty Tables

Avoid empty grid tables. If necessary, provide instructions on how to fill the grid table with data (sap.ui.table.Table, properties: noDataText, showNoData).

Examples:

- If a table is initially empty, provide at least a basic text:\
  *No items available.*\
  Overwrite this whenever a hint can be provided on how to fill the table with data.
- If a table is used together with a [filter bar](filter-bar.md) (as in the [list report](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md)), and is initially empty, use the following text:\
  *To start, set the relevant filters.*
- If a table is used together with a filter bar and the filter does not return results, use the following text:\
  *No data found. Try adjusting the filter settings.*

Adapt the texts above if:

- The standard text is not precise enough for your use case (for example, a search is also offered, or only the search is offered).
- The standard text is misleading (for example, if the data is filled based on a list-detail pattern instead of filter settings).

*Image: Provide meaningful instructions*

#### Invalid State

To show an invalid state of the grid table within the [list report floorplan](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md), show an overlay on the grid table and the corresponding toolbar (sap.ui.table.Table, property: showOverlay). The overlay prevents user interactions.

Use this within the list report floorplan if filter settings have been changed but the grid table is has not yet been updated.

*Image: Grid table with invalid data*

### Item States

To show that an item has been modified, for example, within the global edit flow, add the string *Modified* in an additional column with the label *Editing Status*.

In the default delivery, add a column directly behind the key identifier.

*Image: A modified item*

To show that a modified item contains an error, for example, within the global edit flow, add the string *Contains errors* in the *Editing Status* column and highlight the row accordingly. This string replaces the *Modified* string.

A row with errors should be highlighted in all use cases – for example when the field is visible in the row in edit mode.

*Image: A modified item with an error*

To show that an item is locked, add a transparent-style button with the corresponding icon and the text *Locked by \[name\]* in the *Editing Status* column.

*Image: A locked item*

To show that an item is in [draft](../foundations/best-practices/global-patterns/object-handling/draft-handling.md) state, add a transparent-style button with the text *Draft* in the *Editing Status* column.

*Image: Item in draft state*

Show only one state at a time.

### Numbers and Units

Show the unit of measurement in one of the following ways:

#### Number and Unit in Same Cell

The number and the unit are in the same cell. Do this if sorting and filtering by the unit of measurement are not needed.

For amounts, use a [currency](currency.md) control to display the concatenated string.

*Image: Number and unit of measurement in one cell*

#### Number and Unit in Separate Columns

The number and unit are in separate columns. Do this if sorting and filtering by the unit of measurement are a common use case.

Note that this column can be hidden or moved independently of the column containing the corresponding number. Therefore, be sure to have clear labels for both columns to communicate the dependency.

*Image: Number and unit of measurement in two columns*

Show the unit of measurment on the column header, if the unit of measurement is the same for all rows. If not, show the unit of measurement within the row.

### Drag and Drop

If you offer drag and drop for rearranging items within the table, use drop targets that are between items (sap.ui.core.dnd.DropPosition.Between). This provides better feedback on where the item will be inserted. Show the “move” mouse cursor (sap.ui.core.dnd.DropEffect.Move).

*Image: Drop targets in between items*

Do not combine rearranging items and sorting. If you really need to do so, make sure that there is a dedicated sort criterion for the user-defined sort order, and only offer options for rearranging items if this sort order is set.

Don't

*Image: Do not combine rearranging items with sorting*

Drag and drop is “invisible” on the UI: users can’t see where dragging is available and where it isn’t. In addition, there is no generic keyboard interaction. Drag and drop is also not available on all browsers. For these reasons, provide it only in addition to existing (and visible) UI elements that fulfill the same purpose. For example, offer ([toolbar](table-bar.md)) [buttons](button.md) for moving or for copying and pasting items. These are keyboard operable and available on all browsers.

*Image: Use drag and drop only in addition to existing visible UI elements*

### Context Menu

Use the context menu only as a quick way of accessing functions that are already available elsewhere (for example, as buttons in the toolbar). Don’t just offer actions in the context menu itself, as users might not realize that these actions are available at all.

The context menu can be triggered for the table, row, or cell. However, we do not recommend using context menus for cells: because the content of a cell is a different touch target than the cell itself, opening a cell context menu via touch is quite hard, even in cozy mode.

Do not combine context menus with condensed mode: editable controls fill the entire space inside a cell. Because of this, context menus cannot be opened at all with touch or mouse interaction.

### Actions

You can offer actions for table items in three places: in the table toolbar, inline in a table cell, or per row in a dedicated actions column.

#### Recommendations

Place actions in the **table toolbar** when:

- Actions apply to the entire table or to all items.
- Actions apply to the selected items.

Place actions inline in a **table cell** when:

- The action directly modifies the data in that cell.
- The action depends on the cell content and can vary for each item.

Use a **dedicated actions column** when:

- Actions apply to the entire item.
- Actions depend on the state of the individual item.
- Users prefer to act item by item.

#### Toolbar Actions

Toolbar actions apply to the entire table, to all items, or to the selected items. For selection-based actions, the table must support multi-selection. To trigger actions on multiple items, use a mutli-selection grid table (sap.ui.table.Table, property: selectionMode, value: MultiToggle). Actions in the toolbar can be enabled or disabled based on the selection.

If the use case requires both multi-selection and item-level processing, you can also show the same actions inline or in an actions column.

#### Inline Actions

If an action only affects a single data point in the table, it can be placed inside the table cell for each item. The action can depend on the status of the data (for example, adding or replacing an assignee). Use inline actions with care, since they increase table complexity and size.

#### Row Actions in "Actions" Column

Actions that are applied to a table row can be placed in a dedicated "actions" column. In the grid table, the actions column is provided by the RowAction element. It’s rendered as the last column and remains visible when users scroll horizontally.

If the navigation indicator is used, it is always shown as the last action in the actions column. Additional row actions can be added before it. When multiple row actions are added, they are automatically moved into the overflow, while the navigation indicator always remains visible.

**Info:**

Header for "Actions" Column

When you offer a dedicated column for row actions, you don’t need to show a visible column header label. According to WCAG, it’s sufficient to provide an accessible name for the column header so assistive technologies can announce it. On the row level, actions are self-explanatory. This guidance has been validated by internal and external accessibility experts.

You can also create a custom actions column by placing actions in a separate column. Use this approach only in exceptional cases and implement it with care. **If you use the default actions column, any additional custom actions column must include a visible column header label**.

#### Navigation Action

As mentioned above, the navigation action can be part of the actions column. Alternatively, you can render cell content as a link that triggers navigation.

**Multi-selection in a list-detail scenario:**\
When you use a multi-selection table in a list-detail scenario, it can be unclear which item was last opened (for example, which item is currently shown in the second column of a [flexible column layout](../page-types/page-layouts/flexible-column-layout.md)). In this case, you can display a "navigated" indicator to show which item is currently open.

#### Single Cell

To trigger actions on a single cell, create the corresponding click event. Do not use the cell click event if the cell contains interactive controls, such as links.

#### Add Items

For adding items, place an *Add* or *Create* text [button](button.md) on the [table toolbar](table-bar.md).

- Use *Create* if the [button](button.md) adds a brand new item that doesn’t yet exist on the database.
- Use *Add* if the item already exists and is merely added or assigned to the current object.

Show new items as the first item of the table, with a visual highlight at the beginning of the row.

Enable the shortcut **Ctrl\+Enter** (and ideally **Enter** in addition) to trigger the *Add* or *Create* button.

There are three options for adding an item. In order of priority (most recommended first), these are:

1. **Add the item inline**. Create an empty, editable row as the first item of the table. Show the *Save* [button](button.md) on the [table toolbar](table-bar.md). This option is recommended for simple scenarios with just a few columns and no option to hide columns.
2. **Open a [dialog](dialog.md)** for larger tables with up to 8 editable columns. Save the new item at [dialog](dialog.md) level.
3. **Navigate to a new page**. This behavior should only be used for very complex scenarios that cannot be handled by a [dialog](dialog.md) (for example, tables with more than 8 columns). When the user presses *Save* in the [footer toolbar](footer-toolbar.md) of the create page, navigate back to the table.

Depending on the flow, an item can be in one of three different states:

- **New**: The item was just created inline and is in edit mode (for example, after pressing the *Create* [button](button.md)). It is highlighted with a visual indicator (information state).
- **Recent**: The item was just created and is in read-only mode (for example, if *Create* leads to a [dialog](dialog.md), and *Save* was triggered within the [dialog](dialog.md)). In this case, keep the item highlighted and display it as the first item of the table. Ignore current sort and filter criteria to keep the item visible.
- **Added**: The item has been fully added. It follows the sort and filter settings and also loses the visual highlight. This state is used after:

  - Inline creation: After *Save* was triggered on the [table toolbar](table-bar.md) or at page level.
  - Create with [dialog](dialog.md): A table showing one or several items with the state “Recent” gets updated (for example, after sorting or filtering, or when the browser is refreshed).

In the context of [draft handling,](../foundations/best-practices/global-patterns/object-handling/draft-handling.md) new items are not saved at table level, but rather with the entire draft.

For more details, see the guidelines for [managing objects](../foundations/best-practices/global-patterns/object-handling/manage-objects.md) (including subarticles).

### Editable Content

For editable content, only use the following controls, and only one control per cell:

- [Button](button.md)
- [Input](input-field.md)
- [Date picker](date-picker.md),
- [Select](select.md)
- [Combo box](combo-box.md)
- [Multi-combo box](multi-combobox.md)
- [Multi-input field](multiinput.md)
- [Checkbox](checkbox.md)
- [Rating Indicator](rating-indicator.md)

Only these controls are optimized for all viewing modes of the grid table.

If you need edit mode, change your text controls, such as label, text, link, object status, icons, and currencies, to editable controls as soon as you switch to edit mode, but not before. You can do this by exchanging the controls, for example, from sap.m.Text to sap.m.Input.

For mass editing items:

- Provide multiselection.
- Provide an *Edit* button.
- If several items are selected, clicking the *Edit* button opens a dialog in which the user edits the corresponding fields for all selected items.

For more information, see [Mass Editing](../foundations/best-practices/global-patterns/object-handling/mass-editing.md).

*Image: Interactive controls – In line*

### View Settings

There are several ways to show *Sort* and/or *Filter* settings:

- Column header menu: In all cases, show the corresponding settings in the column header menu.
- [View settings dialog](view-settings-dialog.md): Simple and more flexible with regard to filter settings. No advantage for sorting.
- [Table personalization dialog](table-personalization-dialog.md): Provides complex options for sorting items by several levels. It also provides a query-builder-like approach for filter settings. The complexity of the options is also its downside. Use the table personalization dialog for tables with a large number of items.
- If filtering is a main use case, use the filter bar. In this case, avoid offering additional filter settings on the table. If you do, the filter settings on the grid table work only on the result set provided by the filter bar.

Always be careful when synchronizing the settings in the dialog with the settings from the column header menu.

Trigger the dialogs in one of the following ways:

- **View settings dialog**: Provide several buttons, one for each of these view settings. Each button opens the view settings dialog on the corresponding page.
- **P13nDialog**: Provide a settings button, which opens the table personalization dialog containing all pages.

Use only the view settings you really need.

*Image: Column header menu with view settings*

*Image: Table toolbar with triggers for view settings dialog*

*Image: Table toolbar with trigger for table personalization dialog*

Persist the user settings: When reopening the app, show the grid table with the same sort and filter settings as last defined by this user.

#### Sort

Always sort the table in a meaningful way when it first loads. In most cases, this means sorting by the column that identifies the row. This is usually the first column in the default delivery.

To display the current sort state, an icon is shown in the column header of the most recently sorted column. This icon indicates the sort direction (sap.ui.table.Column, properties: sorted, sortOrder, sortProperty).

For the default sort settings, sort by the column that identifies the row, which is usually the first column in default delivery.

*Image: Column, sorted ascending*

*Image: Column, sorted descending*

The descending sort order must always be the exact reverse of the ascending sort order. For each column, provide a meaningful sort order. For example:

- Sort text alphabetically
- Sort numbers by their value
- Sort status information by the severity of the status:

  - Ascending: Sort status information from positive to negative, with neutral last.
  - Descending: Sort status information from negative to positive, with neutral first.

*Image: Object status sorted ascending, with neutral status last*

*Image: Object status sorted descending, with neutral status first*

- - Ascending with different values per severity level: Sort status information from positive to negative, with neutral last. Sort different values within a severity level (semantic color) alphabetically.
  - Descending with different values per severity level: Sort status information from negative to positive, with neutral first. Sort different values within a severity level (semantic color) alphabetically.

*Image: Object status sorted ascending and alphabetically, from positive to negative with neutral last*

*Image: Object status sorted descending and alphabetically, from negative to positive with neutral first*

#### Filter

To display the current filter state, an icon is shown in the column header of the filtered column (sap.ui.table.Column, properties: filtered, filterProperty, filterValue, filterOperator, defaultFilterOperator, filterType).

*Image: Column, filtered*

### Personalization

Only offer personalization if you need more columns than those that fit on a tablet screen, which is usually five, to fulfill 80% of your main use cases.

Persist the column layout. When a user reopens the app, show the grid table with the same column layout settings as last defined by this user.

#### Add, Remove, and Rearrange Columns

To add, remove, or rearrange columns, use one of the following:

- The [table personalization dialog](table-personalization-dialog.md): It offers some simple settings for column layout. Use this if you have only a few columns to choose from and/or you use the [view settings dialog](view-settings-dialog.md).
- The [p13n dialog](p13n-dialog-popup.md): Besides various complex view settings, it also provides settings for column layout. Use this if you have a large number of columns to choose from and/or you use this dialog anyway for view settings.

In both cases, trigger the dialog via the settings button in the [table toolbar](table-bar.md). As short cut, use **Ctrl\+comma**.

You can also use drag and drop to rearrange columns (sap.ui.table.Table, property: enableColumnReordering). If you allow rearranging via drag and drop as well as via a dialog, keep both places in sync.

#### Resize Columns

Resizing columns works differently on touch and non-touch devices.

- Non-touch devices: Drag and drop the column separator on the right side of the column. Double-clicking the column separator optimizes the width of the column to the data currently loaded into the front end, which is usually about 100 rows.
- Touch devices: Clicking the column header reveals two buttons: one for opening the column header menu, another one for resizing the column. Drag and drop this second button to resize the column.

#### Freeze Columns

To freeze columns, offer the setting in the column header menu (sap.ui.table.Table, property: enableColumnFreeze). Selecing *Freeze* on a column freezes all columns from the first one to the one where *Freeze* is selected. On this column, the menu entry changes from *Freeze* to *Unfreeze*.

*Image: Frozen column*

#### Highlight Items

To show that an item needs attention, a highlight indicator can be shown in front of the item. The highlight indicator can be used to indicate:

- A semantic state, such as red or orange for an error or warning. In this case, use [semantic colors](../foundations/visual/colors/colors.md#semantic-colors).
- Additional information, such as blue to highlight newly added items. In this case, use [semantic colors](../foundations/visual/colors/colors.md#semantic-colors).
- Industry-specific or process-specific states, such as “out of stock” or “excess of inventory”. In this case, use [indication colors](../foundations/visual/colors/colors.md#indication-colors).

Be aware that the highlight is just an indication. It does not tell users exactly what is wrong. Make sure that you provide this information within the table row, ideally in the same color.

For details on the use of highlight colors, see How To Use Semantic Colors / Industry-Specific Colors.

(sap.ui.table.Table, aggregation: rowSettingsTemplate)

*Image: Highlighted items*

### Tables in Object Pages

In the object page, you can use a [responsive table](responsive-table.md#tables-in-object-pages) or grid table and offer navigation to a [list report](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md) with the table types mentioned above. In the [object page](../page-types/floorplans/object-page.md), we advise using the [analytical](analytical-table-alv.md) and [tree tables](tree-table.md) in tab mode.

For more information on the use of tables within the object page, see the [Tables](../page-types/floorplans/object-page.md#tables) section of the *Object Page* article.

### Export to Spreadsheet

On the [table toolbar](table-bar.md), apps can provide a [menu button](button.md) for exporting table data to a spreadsheet. For the export, use the [export to spreadsheet](export-to-spreadsheet.md) function.

*Image: 'Export to Spreadsheet' menu button*

### Paste

The browser paste function can be used to paste data from the clipboard to the table if the focus is on an editable control within the table. The browser paste is triggered with the Ctrl \+ V keyboard shortcut, the table toolbar action, or actions in either the browser context menu or the table generic context menu.

The pasting of a new row or cell follows the [grid table inline creation](grid-table.md#use-the-grid-table-if) paradigm, where new items are created at the bottom of the table. The same happens when the data is pasted and a cell is unselected or focused.

##### Note

Pasting via the browser context menu is unavailable if the table has its own context menu because table context menu takes precedence over the browser context menu.

#### Paste (Overwrite)

Pasting overwrites data present in the table **only** when a cell with data is selected prior to pasting. When a single cell is selected, all the data in the clipboard is pasted into the table, extending from that cell. The paste will overwrite the data contained in those additional cells, too.

##### Note

If a user has selected multiple cells to overwrite, but the focus is placed outside of the selection, pasting will follow the guidelines for [inline creation](grid-table.md#use-the-grid-table-if) as above. This can happen, for example, when the user uses the arrow keys on the keyboard to move the focus.

#### Clipboard Selection Behaviour

If the clipboard has larger data set than the range selected for the paste, only the cells contained within the selection are updated.

On the other hand, if the clipboard has a dataset too small to fill all the cells selected for the paste, the pasted data updates only the selected cells for which there is data.

#### Read-Only

The paste action does not update read-only cells, even if there is data in the clipboard corresponding to those cells, but does update surrounding write cells.

##### Example

If the clipboard contains a range of four columns, and that data is pasted into a table, where column 2 is read-only, only the cells in column 1, 3, and 4 are updated.

## Properties

sap.ui.table.Table

The following additional properties are available for the grid table:

- The property: width defines the width of the grid table.
- The property: rowHeight defines the height of each row in the grid table. Since the height required is calculated automatically by the grid table, this property is only needed rarely.
- The property: columnHeaderHeight defines the height of the column headers. Since the height required is calculated automatically by the grid table, this property is only needed rarely.
- The property: columnHeaderVisible can be used to hide the column headers. Always show the column headers.
- The property: showColumnVisibilityMenu provides an additional entry in the column header menu that allows columns to be shown or hidden. In SAP Fiori, columns are shown and hidden via the table personalization dialog or via the table personalization dialog. Do not use this property.
- The property: visibleRowCount defines the height of the grid table. Show as many rows as fit on the screen.
- The property: visibleRowCountMode defines whether the height of the grid table is fixed or automatically calculated based on the space provided by the underlying container. For automatic calculation, make sure that all rows have the same height.
- The property: minAutoRowCount defines the minimum number of rows that must be shown if the property: visibleRowCountMode is set to “auto”. Show at least three to five rows.
- The property: firstVisibleRow defines the first row shown in the visible area of the grid table. The grid table is scrolled accordingly.
- The property: allowColumnReordering is deprecated. Do not use it. Use the property: enableColumnReordering instead.
- The property: editable does not have a visible effect. Do not use it.
- The property: enableCustomFilter changes the filter entry in the column header menu from an edit box to *Filter…*. Selecting this entry throws an event to which apps can react, for example, by opening a dialog. In general, you should choose the built-in filter over your own implementation. Specifically, keep filtering via the column header menu simple, while offering more advanced options via the table personalization dialog.
- The property: enableBusyIndicator has not yet been fully implemented. Do not use it.
- The property: title adds a line of text on top of the grid table. Do not use this. To add a title to the table, use a toolbar.
- The property: footer adds a short text at the bottom of the table.
- The property: Busy sets the grid table to busy state. While in busy state, the whole table cannot be used and items cannot be read due to an overlay.
- The property: Tooltip does not have an effect. Do not use it.
- The property: alternateRowColors displays the rows with alternating background colors (“banded rows”). Do not use it.

sap.ui.table.Column

The following additional properties are available for the column:

- The property: visible defines whether a column is shown or hidden.
- The property: name defines the name shown in the column header menu for showing and hiding columns. In SAP Fiori, columns are shown and hidden via the table personalization dialog or via the table personalization dialog. Do not use this property.
- The property: headerSpan defines whether one column header is used for one or several columns. To prevent adverse side effects, always use one column header for only one single column. Do not use this property.
- The property: Tooltip does not have an effect. Do not use it.

sap.ui.table.Column

The following additional properties are available for the column:

- The property: visible defines whether a column is shown or hidden.
- The property: name defines the name shown in the column header menu for showing and hiding columns. In SAP Fiori, columns are shown and hidden via the table personalization dialog or via the table personalization dialog. Do not use this property.
- The property: headerSpan defines whether one column header is used for one or several columns. To prevent adverse side effects, always use one column header for only one single column. Do not use this property.
- The property: Tooltip does not have an effect. Do not use it.

## Resources

Want to dive deeper? Follow the links below to find out more about related controls, the SAPUI5 implementation, and the visual design.

#### Elements and Controls

- [Analytical Table](analytical-table-alv.md) (guidelines)
- [Bullet Micro Chart](bullet-micro-chart.md) (guidelines)
- [Comparison Micro Chart](comparison-micro-chart.md) (guidelines)
- [Feed List Item](feedinput.md) (guidelines)
- [Link](link.md) (guidelines)
- [List Report Floorplan](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md) (guidelines)
- [Multi-Input Field](multiinput.md) (guidelines)
- [Responsive Table](responsive-table.md) (guidelines)
- [Stacked Bar Micro Chart](stacked-bar-micro-chart.md)
- [Table Personalization Dialog](table-personalization-dialog.md) (guidelines)
- [Table Toolbar](table-bar.md) (guidelines)
- [Tree Table](tree-table.md) (guidelines)
- [Variant Management](variant-management.md) (guidelines)
- [View Settings Dialog](view-settings-dialog.md) (guidelines)
