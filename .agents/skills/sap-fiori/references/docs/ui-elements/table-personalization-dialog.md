# Table Personalization Dialog

The table personalization dialog allows you to display and modify table settings.

## Intro

The table personalization dialog allows you to display and modify table settings. It is a UI pattern that defines the column order and visibility.

## Usage

### Use the table personalization dialog if:

- You have small [tables](responsive-table.md).
- You have a manageable number of columns.

### Do not use the table personalization dialog if:

- You have large [tables](responsive-table.md).
- You have a lot of columns to manage.

For larger tables you can use the [P13n dialog](p13n-dialog-popup.md) instead.

## Responsiveness

On a desktop and tablet, the control appears as a dialog window.

On smartphone devices, always display the table personalization dialog in full screen mode.

*Image: Smartphone \- Size S*

*Image: Tablet \- Size M*

*Image: Desktop \- Size L/XL*

## Layout

### Position on the Screen

The dialog always opens in a modal window in the center of the screen.

For smartphones, stretch the dialog to fill the entire screen. For tablet and desktop devices, keep the modal window.

### Layout of the Dialog

The table personalization dialog comprises the following five areas:

(1) Header

(2) Toolbar

(3) List Header

(4) Column list

(5) Footer toolbar

*Image: Table personalization dialog – Overview*

## Components

The table personalization dialog contains the following sections:

#### Dialog Header

The header displays the dialog title and the *Reset* button to revert to the initial state.

*Image: Dialog header*

#### Toolbar

The toolbar displays the *Move Column Up* and *Move Column Down* buttons, and the *Search* field.

*Image: Toolbar*

#### List Header

The list header displays the *Select All* [checkbox](checkbox.md) for selecting all columns.

*Image: List header*

#### Column list

The column list displays the available columns. The user can filter the selection using the search field in the toolbar.

*Image: Column list*

#### Footer toolbar

The [footer toolbar](footer-toolbar.md) displays an *OK* and a *Cancel* button.

*Image: Footer toolbar*

## Behavior and Interaction

The table personalization dialog is [resizable](dialog.md#resizable).

### Open the Dialog

To open the table personalization dialog, the user clicks the :icon-action-settings*(Settings)* button on the right-hand side of the table toolbar.

*Image: Table with settings button*

*Image: Table personalization dialog opened*

### Show or Hide Columns

To show or hide columns, the user selects or deselects the [checkbox](checkbox.md) for a column (list item).

*Image: The column is hidden in the table*

*Image: The column is visible in the table*

The user can also show or hide all columns with just one click. A checkbox on the left-hand side of the list header enables all list items to be selected or deselected.

*Image: Show all*

*Image: Hide all*

### Move Columns

Users can change the order of the columns in the table using the :icon-navigation-up-arrow(*Move Column Up*) and :icon-navigation-down-arrow(*Move Column Down*) buttons in the toolbar.

To change the order, click an item (not on the check box, but on the rest of the line), and click the button: Items on top are farthest to the left in the table, items on bottom are farthest to the right.

*Image: Move buttons*

*Image: The column 'Supplier' will be moved. It is not checked, though, therefore the result of moving this column will not be visible in the table.*

### Search/Filter Columns

Users can search for or filter columns using the search field in the toolbar.

*Image: Search field*

The search is a live search (also known as “search-as-you-type”), which is triggered by each character the user enters or deletes. For more information, see [search](search.md).

To clear the filters, the user can delete all characters manually, or use the :icon-decline icon.

The list then shows all columns again.

*Image: Search while you type*

### Reset Personalization

The *Reset* button in the dialog header resets all settings to the initial state.

If the table personalization dialog is used together with [variant management](variant-management.md), the button resets the changes to the initial state of the selected variant.

*Image: Reset button*

### Confirm/Cancel Changes

The changes are applied when the user closes the dialog with the *OK* button.

The *Cancel* button closes the dialog without applying the changes.

*Image: OK and Cancel buttons*

## Resources

#### Elements and Controls

- [Toolbar](toolbar-overview.md) (guidelines)
- [Button](button.md) (guidelines)
- [Search](search.md) (guidelines)
- [List](list-overview.md) (guidelines)
- [Footer Toolbar](footer-toolbar.md) (guidelines)
