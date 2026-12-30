# Flag and Favorite

You can let users flag objects for follow-up, or mark frequently-used objects as favorites.

## Intro

You can let users **flag** objects for follow-up, or mark frequently-used objects as **favorites**. When an object is flagged or marked as a favorite, the corresponding [object marker](object-display-elements.md) appears next to it:

- A small flag indicates that the object is flagged.
- A small star indicates that the object is marked as a favorite.

*"Flag" and "Favorite" icons*

*Image: Object marked as a favorite*

## Usage

- Offer the *Flag* option if users need to flag objects for later reference and follow-up.
- Offer the *Favorite* option if users need to mark frequently-used objects.

**Info:**

The flag and favorite behavior is not support by SAP Fiori Elements

**Info:**

The markFlagged and markFavorite properties are deprecated for the object header (sap.m.ObjectHeader) and the object list item (sap.m.ObjectListItem). When using these controls, please use the marker aggregation of sap.m.ObjectMarker instead.

## Responsiveness

The *Flag* and *Favorite* markers are normally displayed as icons (rather than text) on all screen sizes. If you implement the overflow toolbar, you can specify how the *Flag* and *Favorite* actions are handled when there is a shortage of space on the toolbar (move to overflow menu as necessary, always show on toolbar, always show in the overflow menu). For more information, see the [toolbar overview](toolbar-overview.md).

*Image: Favorite icon shown in the overflow*

## Layout

The position of the flag or favorite marker depends on the UI control or floorplan. The button for making the setting appears in the relevant toolbar.

### Object Header (Object Page)

In the object header, the markers appear right next to object title. The icon button for setting the status appears in the [header toolbar](header-toolbar.md).

*Image: Object marked as a favorite in the object header*

### Object List item

In an [object list item](object-list-item.md), the marker appears in the first status line.

*Image: Flagged item in an object list*

### Tables

In [tables](../foundations/best-practices/ui-elements/tables/table-overview.md) and [list reports](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md), the marker for a line item shows right beside the checkbox. To make the settings, users need to drill down into the object itself.

*Image: List report item marked as a favorite*

### Custom List Item

In custom lists, the position of the *Flag* or *Favorite* icon depends on whether it is read-only or interactive:

- If the *Flag* or *Favorite* marker is **read-only**, place it **after the text**.
- If the *Flag* or *Favorite* marker is **interactive**, place it **before the text**.

## Behavior and Interaction

Users switch the setting on or off by clicking the *Flag* or *Favorite* button (icon), which behaves as a toggle.

## Resources

#### Elements and Controls

- [Object Display Components](object-display-elements.md) (guidelines)
- [Toggle Button](button.md) (guidelines)
- Object Header (guidelines)
- [Object List Item](object-list-item.md) (guidelines)
- [List Report](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md) (guidelines)
- [Message Toast](message-toast.md) (guideines)
