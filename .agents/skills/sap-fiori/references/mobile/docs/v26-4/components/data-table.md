# Data Table

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/data-table) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/data-table/usage)

Component: Fiori: DataTableView

## Intro

The data table is a grid layout of columns and rows showing labeled data, such as numbers, text, and images.

*Data table on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../media/data-table-01-09dedcad.png -->

*Data table on compact screen (left) and expanded screen (right)*

## Usage

**Do**

- Use data tables when the user needs to compare multiple sets of data across items in a large data set.
- Use data tables as a tool to query, consume, and navigate to specific data.
- Use data tables if there are at least two columns or more of data parameters.

**Don't**

Don’t use data tables when the user doesn’t need to compare multiple attributes across items.

**Top tips**

- The text alignment within the data table columns depends on the type of content to maximize legibility.

  - Left aligned: first column (from the left), text value column, string value column
  - Right aligned: numeric value column, such as currency, distance, or time duration.
- The maximum number of lines of text is two. Users can choose to determine the maximum height of text line as one or two.
- If the text is longer than the maximum number of lines, the text will be truncated.
- If there are more than two columns, any one column will have a maximum width including padding of 50% of the screen width to avoid a column to take up too much space. This width can be overridden.
- If the content exceeds the width of the column, the content will be truncated or switched to a two line if the data table is set to two lines.

*Text alignment in table cell (image omitted)* <!-- offline: ../../media/data-table-02-109a0ab4.png -->

*Text alignment in table cell*

*Maximum height of a row and maximum width of a column (image omitted)* <!-- offline: ../../media/data-table-03-1873be7a.png -->

*Maximum height of a row and maximum width of a column*

## Anatomy

**A. Header Rows** Located at the top of each column is a label. It’s recommended for the data table to have at least three columns.

**B. Data Rows**
Follows after the header row. There is no maximum number of data rows.

**C. Sticky Horizontal Column (Optional)**
The first column can be sticky (mobile only).
The sticky column’s maximum width is 30% of the screen width in order to not take up too much space. Any content that is longer will be truncated.

**D. Divider (Optional)**
Between the first and second column a divider can be displayed. If the first column is set to sticky (Mobile only), a divider must be added.

**E. Chevron Column**
The user can tap on a row or on the chevron to navigate to the row details.

*Data table anatomy (image omitted)* <!-- offline: ../../media/data-table-04-9c3a2fc6.png -->

*Data table anatomy*

## Behavior and Interaction

### Scrolling

The header stays at the top as the user scrolls. A drop shadow will appear once the user scrolls to differentiate the header and data rows.

Horizontal, vertical, and diagonal scrolling are available to allow for flexibility.

*Animation · Horizontal scrolling (image omitted)* <!-- offline: ../../media/data-table-05-0c8228b6.gif -->

*Horizontal scrolling*

*Animation · Vertical scrolling (image omitted)* <!-- offline: ../../media/data-table-06-9f3adcea.gif -->

*Vertical scrolling*

*Animation · Diagonal scrolling (image omitted)* <!-- offline: ../../media/data-table-07-3613e6d5.gif -->

*Diagonal scrolling*

### Push to View

The user can tap on any row to see the row details in a key object cell view.
This allows users to be able to see the full row at once, or view the full text of any truncated text.

*Animation · Opening the key object cell view (image omitted)* <!-- offline: ../../media/data-table-08-361bbaec.gif -->

*Opening the key object cell view*

### Inline Edit

In the inline edit mode, users can edit multiple lines without opening the key object cell view. To activate the inline edit mode, users have to tap on the “Edit” icon in the top app bar.

When the inline edit is activated, the chevron column on the right is hidden and it is not possible to open the key object cell view while editing. The user can tap on a cell to select it. The selected cell gets highlighted with a blue border.

The inline edit mode is available for text, list picker and time picker.

*Animation · Activate the inline edit mode and select a text cell (image omitted)* <!-- offline: ../../media/data-table-09-199698dc.gif -->

*Activate the inline edit mode and select a text cell*

If there is an invalid entry, the cell is highlighted in red and a banner with an error message pops up. If the user deselects the cell, the error is still visible with a red underline and a banner with an error message is displayed.

*Invalid cell entry and banner with error message while cell is selected (left) and cell is deselected (right) (image omitted)* <!-- offline: ../../media/data-table-10-4bd5e5c7.png -->

*Invalid cell entry and banner with error message while cell is selected (left) and cell is deselected (right)*

To save the changes, users have to tap on the “Save” button in the top app bar. We recommend showing a [snackbar](feedback/snackbar.md) with a confirmation message stating that new changes have been saved.

If users want to discard the new changes, they must tap on the “x”.
A dialog appears and the users have to confirm that they want to discard all changes.

*Animation · Discard changes in the inline edit mode (image omitted)* <!-- offline: ../../media/data-table-11-e9d2cb29.gif -->

*Discard changes in the inline edit mode*

## Adaptive Design

### Dynamic Width Column

- The dynamic column takes up all the remaining space after the widths of the other columns are determined.
- A row contains only one dynamic column.

*Table columns with dynamic width (image omitted)* <!-- offline: ../../media/data-table-12-ba4841d4.png -->

*Table columns with dynamic width*

### Maximum Height of a Row

- The maximum number of lines of text is two. Users can choose to determine the maximum height of text line as one or two.
- If the text is longer than the maximum number of lines, the text will be truncated.

### Maximum Width of a Column

- If there are more than two columns, any one column will have a maximum width including padding of 50% of the screen width to avoid a column to take up too much space. This width can be overridden.
- If the content exceeds the width of the column, the content will be truncated or switched to a two line if the data table is set to two lines.

*Maximum height of a row and maximum width of a column (image omitted)* <!-- offline: ../../media/data-table-03-1873be7a.png -->

*Maximum height of a row and maximum width of a column*

## Resources

Development: [DataTableView](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/data-table.html)

SAP Fiori for iOS: [Data Table](https://www.sap.com/design-system/fiori-design-ios/components/data-table)
