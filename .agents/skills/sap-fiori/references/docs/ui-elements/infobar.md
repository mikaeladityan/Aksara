# Infobar

The infobar is a type of toolbar that appears above a list or panel, and shows filter or selection settings.

## Intro

The infobar is a type of [toolbar](toolbar-overview.md) that appears above a list or panel, and shows filter or selection settings:

- **Filter criteria**: The infobar indicates the filter criteria that have been applied for a filter, for example on a table or list. Do not show the infobar if no filter is applied.
- **Selected items:** In a [multi-select](select-dialog.md) dialog, the infobar shows the number of selected items.

*Image: The infobar is placed above the content and shows the applied filters*

## Responsiveness

The bar has the same height, text size, and icon size in both cozy and compact formats. The text inside the bar is truncated if there’s not enough space.

## Types

The infobar is shown in the following situations:

- After a general filter has been applied
- After the user has selected multiple items in a select dialog

### General Filter

All applied filters are shown as labels in the infobar.

*Infobar after a filter has been applied*

### Multiple Selection

If the user selects multiple items, the infobar shows the number of selected items. For more information, see [select dialog](select-dialog.md).

*Image: Infobar after multiple items have been selected*

## Components

The infobar is a [toolbar](toolbar-overview.md) that consists of a label on the left side and an icon on the right side.

The label shows the filter criteria, and the icon selected depends on the use case.

### General Filter and Multiple Selection

No icon is shown. The only exception is the *Cancel* icon, which is used to reset the current filter criteria. For more information, see the [responsive table](responsive-table.md#filter).

*Image: Infobar with optional 'Cancel' icon*

## Behavior and Interaction

The bar can have two active areas: either the entire bar can be active, or if an icon is added, it creates a second active area. We recommend that you use the active behavior for the bar and the icon.

### Bar Area

When the user clicks the bar, the filter dialog from the [view settings dialog](view-settings-dialog.md) is shown. If only one filter is applied, the filter can be changed directly in the detailed filter selection. If more than one filter is applied, the filter dialog shows a list with general filter categories.

*Image: Clicking the infobar with a single filter shows the detailed filter selection*

*Image: Clicking the infobar with multiple filters shows the filter categories*

### Icon Area

*Cancel*: The user clicks the icon to delete the current filter settings. We recommend using the cancel icon.

### States

The infobar has two states – active and non-active (non-clickable). If set to non-active, the whole bar turns gray and the user cannot interact with it.

*Infobar \- Active state*

*Infobar \- Non-active state*

## Properties

The infobar is not a separate control. If you want to build an infobar, you need to use the sap.m.Toolbar control.

To achieve the infobar design, set the design property of the toolbar to “info”.

## Resources

#### Elements and Controls

- [Select Dialog](select-dialog.md) (guidelines)
- [Toolbar](toolbar-overview.md) (guidelines)
- [View Settings Dialog](view-settings-dialog.md) (guidelines)
