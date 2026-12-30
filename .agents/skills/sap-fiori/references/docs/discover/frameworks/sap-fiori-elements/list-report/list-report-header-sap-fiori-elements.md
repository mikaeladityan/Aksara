# List Report – Header

**Info:**

No longer maintained, this article reflects the SAPUI5 version 1.136 release of SAP Fiori Elements for OData V2 and SAP Fiori Elements for OData V4.

To explore the design capabilities of SAP Fiori elements for OData V4 and the various options for the building blocks, and to experiment with their behavior – both standalone and when used in standard floorplans or custom pages, see: the SAP Fiori Development Portal.

## Intro

The SAP Fiori elements list report template supports the features and settings for the list report header detailed below.

For design information, see the [List Report Floorplan](../../../../page-types/floorplans/list-report-floorplan-sap-fiori-element.md) guidelines and the links below.

**Warning:**

Put all controls for searching and filtering data in the list report filter bar.

**Do not** include the search or filter options that are available in the table header.

## Feature Availability

| **Features** | **Availability** |
|---|---|
| Page-Level View Management | Default, you can turn it off. |
| Share Menu | Default |
| Manual Update Mode | Default |
| Live Update Mode | Available |
| Search | Available |
| Filter Bar | Default |
| Initial State of Header | Default:<br>• Expanded on large screens<br>• Collapsed on medium and small screens when the application is configured to load the list report data on app launch |
| Pin Button | With SAP Fiori elements for OData V4, turned on when the list report contains at least one responsive table. |
| Editing Status Filter | Default for draft-enabled applications.<br>You can hide it. |
| Input Controls for Filters | Default |
| Adapt Filters UI Element | • Default: dialog with SAP Fiori elements for OData V2<br>• Default: popover with SAP Fiori elements for OData V4 |

## Feature Details

### Page-Level View Management

By default, page-level view management is enabled and the header displays a page title.

You can disable it.

**Guideline:**

If you disable page-level view management, you must display a header title.

For more information, see [Header Title](../../../../page-types/page-layouts/dynamic-page-layout.md#header-title).

### Share Menu

By default, the header contains the generic *Share* menu with the global actions *Send Email* and *Save as Tile.* It can also include the:

- *Share in SAP Jam* menu item when SAP Jam integration is configured.
- *Microsoft Teams \> As Chat* and *As Card* options when the required settings have been made by the system administrators of SAP S/4HANA or SAP S/4HANA Cloud. This feature is part of collaborative ERP (enterprise resource planning), which integrates the best of SAP S/4HANA or SAP S/4HANA Cloud with Microsoft Teams. It’s not available for all users. When available, the menu item opens a separate window where users can directly share a link to a business application in the SAP S/4HANA or SAP S/4HANA Cloud system with co-workers.

With SAP Fiori elements for OData V4, you can control the visibility in the *Share* menu of the *Send E-mail* and *Share: Microsoft Teams*.

**Save as Tile**

The tile created opens the list report with the same results shown at the time the tile was saved.

Users can also save a dynamic tile for results shown after the users have filtered for a relative date value, such as today or this year.

For more information, see:

- [Share (Generic)](../../../../ui-elements/header-toolbar.md#share-generic-4)
- Collaboration

**Hint:**

For more information, refer application developers to:

- The Share Functionality
- Integrating Microsoft Teams for SAP S/4HANA Cloud
- Integration with Microsoft Teams for SAP S/4HANA

### Update Mode

By default, the update mode is manual.

You can enable live update mode instead.

For more information, see [Update Mode](../../../../ui-elements/filter-bar.md#update-mode).

### Search

By default, the search is disabled.

You can enable it.

The limit for search strings is 1000 characters.

**Guideline:**

Work with the development team to define the searchable properties in the data.

For more information, see [Search](../../../../ui-elements/search.md).

### Filter Bar

SAP Fiori elements for OData V2 uses the [smart filter bar](../../../../ui-elements/filter-bar.md).

SAP Fiori elements for OData V4 uses the [filter bar](../../../../ui-elements/filter-bar.md).

With SAP Fiori elements for OData V4, you can also show a *Clear* button on the filter bar to let users:

- Remove all filter values
- Reset the value in the *Editing Status* filter to All

**Warning:**

Put all controls for searching and filtering data in the list report filter bar.

**Do not** include the search or filter options that are available in the table header.

### Initial State of Header

The default behavior is shown below:

| **Screen Size** | **Application Starts with Data** | **Application Starts without Data** |
|---|---|---|
| **S** | Collapsed | Expanded |
| **M** | Collapsed | Expanded |
| **L** | Expanded | Expanded |
| **XL** | Expanded | Expanded |

### Pin Button

With SAP Fiori elements for OData V4, the *Pin* :icon-pushpin-off/*Unpin* :icon-pushpin-on buttons are displayed under the header when a list report contains at least one responsive table,

The pin option keeps the header collapsed or expanded when the user scrolls.

The grid table and the analytical tables are not scrollable so the *Pin* :icon-pushpin-off/*Unpin* :icon-pushpin-on buttons are **not** displayed when the list report contains only these types of table.

For more information see, [Pinning the Header Content](../../../../page-types/page-layouts/dynamic-page-layout.md#pinning-the-header-content).

### Editing Status Filter

By default, the filter is enabled for draft-enabled applications. You can disable it.

The filter is a select control. Its values and corresponding results are as follows:

- *All* (Default value):

  - All saved (or active) versions of the documents for which the current user has no drafts
  - All the users own drafts of unsaved changes to existing documents. The version last saved before the user began editing the draft is not shown in the results.
- *All (Hiding Drafts)*: Only the saved objects.
- *Own Draft*: Drafts that the current user can display or edit.
- *Locked by Another User:* Saved versions that are locked by other users. The current user cannot edit these versions.
- *Unsaved Changes by Another User*: Saved versions that were edited by another user but are no longer locked. The current user can edit and overwrite these versions, and the previous draft will be overwritten.
- *No Changes*: Saved versions with no corresponding draft.

For more information, see [Draft handling](../../../../foundations/best-practices/global-patterns/object-handling/draft-handling.md).

### Input Controls for Filters

You can decide which filter/input controls to use and set the following for them:

- The properties available as a filter criterion
- The labels for the filter fields
- The default filter values
- Mandatory filters: Marked by an asterisk (\*), they always show in the filter bar.
- Type-ahead for values entered
- Value help lists\
  By default, a dialog conditions tab is displayed for the value help. Remind application developers to define the right value help options.

**Hint:**

For information on defining the value help, refer application developers to Field Help.

You can also:

- Decide on the selection controls for the filters
- Restrict the values accepted in the field. By default, the field accepts multiple values.

**Guideline:**

**Date Picker and Date / Time Picker**

By default, filter fields for the date picker (sap.m.DatePicker)and date/time picker (sap.m.DateTimePicker) result in a control that opens a dialog for adding **multiple** dates.

When your use case requires a date/time picker for a **single** value, specify this to the the application developers because it requires explicit configuration.

For more information refer them to: Configuring Filter Fields.

For more information, see:

- [Filter/Input Controls](../../../../ui-elements/filter-bar.md#filter-input-controls)
- [Selection Controls](../../../../foundations/best-practices/ui-elements/which-selection-control-to-use.md)

### Adapt Filters

By default, SAP Fiori elements for OData V2 uses the *Adapt Filters* dialog and SAP Fiori elements for OData V4 uses the *Adapt Filters* popover.

You can configure the following:

- Filters that are initially visible in the expanded filter bar. When you set filters to be visible by default, they are displayed under the Basic group in the dialog.
- Additional groups for the filters
- Show input fields: Visible by default. You can hide the *Hide value/Show value* button.

Users can add additional fields through views.

The *OK* and *Cancel* buttons are displayed when the application team or the user has chosen manual [update mode](../../../../ui-elements/filter-bar.md#update-mode) for the filter bar.

By default, the *Reset* button is displayed, you cannot change this.

For more information, see: [Adapt Filters](../../../../ui-elements/filter-bar.md#adapt-filters-dialog).

## Related Links

#### Elements and Controls

- [List Report Floorplan](../../../../page-types/floorplans/list-report-floorplan-sap-fiori-element.md) (guidelines)
- [Smart Filter Bar](../../../../ui-elements/filter-bar.md) (guidelines)
- [Filter Bar](../../../../ui-elements/filter-bar.md) (guidelines)
- [Views (Variant Management)](../../../../ui-elements/variant-management.md) (guidelines)
