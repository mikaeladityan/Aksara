# Object Cell

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/list-view-cells/object-cell) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/list-view-cells/object-cell/usage)

Component: FioriObjectCell

## Intro

Object cells consist of text, images, or icons. They can be configured in various ways to accommodate a wide range of use cases.

*Intro 1 (image omitted)* <!-- offline: ../../../media/object-cell-01-5baa98da.png -->

*Object cell on compact (left) and expanded screen (right)*

## Usage

**Do**

Use an object cell to preview information about an item in a list format.

**Don't**

Don’t use an object cell to compare attributes from different list items. Use a data table instead.

## Anatomy

An object cell may contain text labels, images, or icons each with a specific purpose. These content types are structured in the following way and can be reconfigured, added or removed:

**A. Container**

The container holds all content types. The container height depends on the height of the tallest vertical element while the container width is defined by the view.

**B. Unread Indicator (Optional)**

The unread indicator informs users about new or unseen object cells. It automatically disappears after the user views the content or interacts with it.

**C. Left Icon Stack (Optional)**

A set of up to two vertically stacked icons can be displayed on the far left. These icons provide information about the object, such as whether it is unread or if it has attachments.

**D. Title Area**

The title area is used to place the main text content related to the object. The title area is limited to three lines of text, (title, subtitle, and caption) and is the only mandatory content for the object cell.

**E. Main Content**

The main content is the main area for text content. It allows for a title, subtitle, caption, description, rating control, avatar row, status info label and tags. The title is the only mandatory content for the object cell.

**F. Description (Optional)**

A description can be used to provide additional information about the object. The description label can wrap up to three lines and will truncate after that. On compact and medium screens, it appears at the bottom of the main content. On expanded screens, the description is displayed in its own column.

**G. Status Info (Optional)**

The status info is a vertically stacked arrangement consisting of labels and/or icon types that are displayed towards the right. The icons or labels can be used to indicate the condition of the item, such as its priority or status.

**H. Action Area (Optional)**

The action area is used to add secondary actions in addition to the primary action of drilling down. These secondary actions can include information disclosure, download options, or an overflow menu.

*Anatomy 2 (image omitted)* <!-- offline: ../../../media/object-cell-02-c97ed739.png -->

*Anatomy of the object cell*

## Behavior and Interaction

The following are behaviors found throughout all object cells. These behaviors can be enabled or disabled depending on the app’s needs.

### Drill-Down

As the most basic interaction model, the object cell uses drill down to navigate to another page.

*Animation · Drill-Down 3 (image omitted)* <!-- offline: ../../../media/object-cell-03-78254af6.gif -->

*Navigating to another page using drill down*

### Selection Mode

The selection mode is activated via the edit icon and allows users to select multiple or all object cells within a list. When in selection mode, a checkbox control will transition from the left side of the screen while the default app bar actions transform into actions relevant to the user’s task.

*Animation · Selection Mode 4 (image omitted)* <!-- offline: ../../../media/object-cell-04-bf55ec69.gif -->

*Selecting items within a list*

### Swipe

Secondary actions can also be hidden and are activated by either swiping left or right. Different types of actions can be determined by an app’s needs such as delete, mark as favorite, pin, or archive.

*Animation · Swipe 5 (image omitted)* <!-- offline: ../../../media/object-cell-05-491274bc.gif -->

*Deleting an item with a swipe action*

### Overflow Menu

The overflow menu opens directly above or below the overflow menu icon button.
The direction in which the overflow menu opens is determined by the native Android system.

*Animation · Overflow Menu 6 (image omitted)* <!-- offline: ../../../media/object-cell-06-fc2483ba.gif -->

*selecting the overflow icon of an object cell and opening the action menu*

## Variations

Different variations of the object cell can be created by reconfiguring different content types. Moving in this modular approach allows it to cover simple as well as complex requirements.

### Navigation

As the most basic configuration, this variation’s primary function is to navigate to a specific page. This variation consists only of the container and the title area.

*Single-line object cell used to navigate to a specific page (image omitted)* <!-- offline: ../../../media/object-cell-07-c1c1883c.png -->

*Single-line object cell used to navigate to a specific page*

### Preview

The most common variation is used to preview information of an object and navigate to view the entirety of the object, usually as an object page. This variation consists of but is not limited to a container, image, title area, and description.

*Three-line object cell used to surface an object's detail (image omitted)* <!-- offline: ../../../media/object-cell-08-95a786c7.png -->

*Three-line object cell used to surface an object's detail*

### Contact

The contact variation is similar to the preview variation but provides quick access to various methods of communicating with a contact. This variation consists of but is not limited to a container, image, title area, and actions.

See [Contact Cell](contact-cell.md) for more information.

*A two-line object cell with multiple inline actions on the right (image omitted)* <!-- offline: ../../../media/object-cell-09-6ffcecb8.png -->

*A two-line object cell with multiple inline actions on the right*

### Single Action

The single action object cell variation is used to display an object with a specific action, such as downloading a document or adding an item to a cart. An icon or button on the right is used to indicate the action. The button can also be set to act as a toggle, such as in “Follow/Unfollow”.

*Single Action 10 (image omitted)* <!-- offline: ../../../media/object-cell-10-939329fd.png -->

*Object cell with single action on the right*

### Control

The control variation displays information and controls. This variation consists of a container, text area, and control. The controls that can be used in this variation are a radio button and a checkbox.

*A single-line object cell with a radio button on the left (image omitted)* <!-- offline: ../../../media/object-cell-11-552a10b2.png -->

*A single-line object cell with a radio button on the left*

## Adaptive Design

The object cell is supported in both mobile and tablet devices. All content types are supported in both device sizes (i.e. Description is now supported in mobile).

*Object cell on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../../media/object-cell-12-96cac2e7.png -->

*Object cell on compact (top) and expanded screen (bottom)*

## Resources

Development: [FioriObjectCell](../../../sdk/object-cell.md), [ObjectCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/object-cell.html), [GridObjectCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/grid-object-cell.html), [GridTableRow](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/grid-table-row.html), [ContactCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/contact-cell.html)

SAP Fiori for iOS: [Object Cell](https://www.sap.com/design-system/fiori-design-ios/components/table-view-cells/object-cell)

Material Design: [Lists](https://material.io/components/lists)

Related Components/Patterns: [Checkbox](../input-and-selection/checkboxes.md), [Radio Button](../input-and-selection/radio-button.md), [Card Cell,](../cards-and-layouts/card-body.md#variants-for-cards) [Rating Control](../rating-control.md), [Tags](../tags.md), [Status Info Label,](../status-info-label.md) [Menu](../menu.md)
