# Object Page – Overview

**Info:**

No longer maintained, this article reflects the SAPUI5 version 1.136 release of SAP Fiori Elements for OData V2 and SAP Fiori Elements for OData V4.

To explore the design capabilities of SAP Fiori elements for OData V4 and the various options for the building blocks, and to experiment with their behavior – both standalone and when used in standard floorplans or custom pages, see: the SAP Fiori Development Portal.

## Intro

The SAP Fiori elements object page template supports the features and settings for the overall object page behavior detailed below.

For design information, see the [Object Page Floorplan](../../../../page-types/floorplans/object-page.md) guidelines and the links below.

**Warning:**

**Always** build the object page using the [dynamic page header](../../../../page-types/floorplans/object-page.md#dynamic-page-header-mandatory).

Set the [shellbar page title](../../../../ui-elements/shell-bar.md) to the name of the business object shown in the object page to indicate the user’s position in the system.

**Do not** use the current implementation of the “page view management” feature in SAP Fiori elements. This feature is technically available for object pages, but we are still working on the final design.

## Feature Availability

| **Features** | **Availability** |
|---|---|
| Illustrated Message for Unfound Page | Default<br>See Illustrated Message. |
| Unsaved Changes Warning | Default for the main object page in draft-enabled applications when the user navigates to:<br>• Another application without saving changes. You can turn it off.<br>• The previous page without saving changes. |
| Message Toast on Discard | Default for drafts where the user has made changes before discarding them |

## Feature Details

### Unsaved Changes Warning

By default, in draft-enabled applications, on the main object page, a message warns users of unsaved changes when the users navigate:

- **Forward** to another application without saving changes in edit mode or without entering data for a new object in create mode.

You can ask the application developers to turn the message off for forward navigation. The draft is kept for the user to return to later.

- **Backward** to the previous page without saving changes in edit mode or the data entered for a new object in create mode.

*Warning for unsaved changes in edit mode*

*Warning for unsaved changes in create mode*

Depending on whether the object page is in edit or create mode, the message lets the users opt to:

- Save changes in edit mode
- Create the object in create mode
- Keep the draft
- Discard the draft
- Cancel the navigation

**Info:**

The *Warning* message is **not displayed** when the user navigates backward without entering data for a new object in create mode. The object is discarded.

### Message Toast on Discard

When the user makes changes in a draft, then discards it, a message toast is displayed to confirm the successful discard. The message text depends on the action that resulted in the draft, as follows:

| **Action** | **Message text** |
|---|---|
| Create | “Draft discarded” |
| Edit | “Changes discarded” with SAP Fiori Elements for OData V2<br>“Draft discarded” with SAP Fiori Elements for OData V4 |

When the user discards a draft without making changes in it, no message toast is displayed.
