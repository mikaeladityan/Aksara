# List Picker Form Cell

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/list-picker-form-cell) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/list-picker-form-cell/usage)

Component: List Picker, Fiori: GenericListPickerFormCell

## Intro

A list picker form cell allows for the selection of one or more options among values within a defined category. It serves as the entry point to a list of available values for that category and summarizes the selected value.

*List picker form cell on a compact (left) and expanded screen (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-01-737faa66.png -->

*List picker form cell on a compact (left) and expanded screen (right)*

## Usage

**Do**

- Use a list picker form cell when the size and nature of available options are unknown or dynamic, for example, data from a database.
- Use a list picker form cell when the available options have or can be displayed with a consistent structure, for example, text or object cells.

**Don't**

- Don’t use the list picker form cell for boolean options (e.g., true/false or yes/no), use the switch instead.
- Don’t use a list picker if the selection requires complex input, for example, entering text, manipulating sliders, or interacting with multiple elements simultaneously.

**Top tips**

Use an asterisk (\*) next to the list picker form cell label to indicate that the input is required. For broader or less experienced audiences, include a note such as “Fields marked with an asterisk are required” at the top or bottom of the page, and repeat this consistently across the app.

## Anatomy

### List Picker Form Cell

**A. Label**

The label defines the topic or the name of the list. It may have an asterisk next to it to indicate that the input is required.

**B. Selected Values**

This area shows an overview of the selected values. When it’s empty, it can be used to display prompt text.

**C. Helper Text (Optional)**

The helper text provides additional information about the selection, such as hints, requirements, etc.

**D. Chevron Button**

The chevron button indicates the tapping and drilling-down capability of the form cell.

*List picker form cell anatomy (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-02-eede8774.png -->

*List picker form cell anatomy*

### List Picker Selection View

**A. Value Lists**

The value list displays a list of items within a specific category. Each value list contains a section header, an optional button, and list items.

**B. Section Header**

The section header describes all values within the grouped list and gives users the ability to select or deselect all values at once. The title, button label, and button functionality can be customized based on users’ needs.

**C. “Close” Button**

The “Close” button discards the changes and quits the selection view.

**D. Reset & Search (Optional)**

The search function helps the user quickly find a specific value from the list. The reset button can revert the selection to a default state.

**E. Anchor Button**

The anchor button appears in the selection view during scrolling and floats over the value list. It can take users back to the top of the list.

This feature is applicable to multi-select only.

**F. Prompt Text (Optional)**

The prompt text is a short and brief instruction for users.

**G. “Apply” Button**

The “Apply” button saves a user’s selection to the list picker form cell. It’s optional for the single-select list picker.

*List picker selection view anatomy (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-03-1710a19c.png -->

*List picker selection view anatomy*

## Behavior and Interaction

### Select and Apply

To select and apply values from a list, users can tap on the list picker form cell and drill down to the list picker selection view, where they can tap on values to select or deselect them.

- If the value list is long, users can scroll down and view more options in the expanded bottom sheet.
- To quickly review their selections, users can use the anchor button to go back to the top.

Once users have made their selections, they can save the changes by tapping the “Apply” button. The selected values are displayed in the list picker form cell, giving users an overview of their selection.

*Animation · Interaction of selecting and applying values (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-04-3adeb52c.gif -->

*Interaction of selecting and applying values*

### Discard Changes

Users may exit the selection view by tapping on the “Close” button. To prevent users from accidentally losing their changes, consider adding an additional confirmation dialog.

Please refer to [List Picker Detailed User Flow](https://www.sap.com/wp-content/uploads/sites/57/2024/04/List-picker_24.4_userflow.png) to learn more about the existing options and behaviors.

*Interaction of discarding changes (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-05-a953fa74.png -->

*Interaction of discarding changes*

### Validation Message

A validation message warns users that input fields must not be empty.
The validation message should be concise. We recommend using one line of text only.

*List picker form cell with success message (top) and error message (bottom) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-06-cd72f11d.png -->

*List picker form cell with success message (top) and error message (bottom)*

## Variations

### List Picker Form Cell

#### Active State

*Single selection without “Apply” button (left) and multi-selection without “Selected Value” list (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-07-a93b57ee.png -->

*List picker form cell active state*

#### Error State

We suggest to retain the error message for clearer indication of the error state.

*Single selection without “Apply” button (left) and multi-selection without “Selected Value” list (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-08-3ced245c.png -->

*List picker form cell error state*

#### Disabled State

Used to indicate items that cannot be changed, edited, or tapped.

*Single selection without “Apply” button (left) and multi-selection without “Selected Value” list (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-09-46b832fd.png -->

*List picker form cell disabled state*

#### Read-only State

For read-only state, the layout remains the same as other states, except the chevron is removed.

*Single selection without “Apply” button (left) and multi-selection without “Selected Value” list (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-10-74625602.png -->

*List picker form cell read-only state*

### Selection Type

The list of values can be either single-select ([radio buttons](radio-button.md)) or multi-select ([checkboxes](checkboxes.md)).

#### Single Selection

To enable rapid selection, consider hiding the “Apply” button.

#### Multi-Selection

To display all selected values, consider enabling the “Selected Value” list.

*Single selection without “Apply” button (left) and multi-selection without “Selected Value” list (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-11-d395e61c.png -->

*Single selection without “Apply” button (left) and multi-selection without “Selected Value” list (right)*

### Value Type

#### Text Value

Text value is a common type of data to be displayed in the list.

By default, the text is displayed on the right side of the selection control and can be wrapped in several lines.

#### Custom Contents

Users can insert self-defined contents such as the [object cell](../list-view-cells/object-cell.md) and contact cells into a list picker item when additional information is needed to be shown.

When displaying object cells in a list, make sure the layout is simple to make the checkbox / radio buttons prominent.

*Multi-selection in text format (left) and in object cell format (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-12-54c65b63.png -->

*Multi-selection in text format (left) and in object cell format (right)*

### Value List

In a list picker, there may be one or multiple value lists. The section header and button are customizable based on product needs. For multi-selection, there are two default value lists:

- **“Selected” Value List (Optional):** The “Selected” value list summarizes the values that have been selected and appears at the top of the list. Users can deselect all values at once by tapping the “Deselect All” button.
- **“All” Value List:** The “All” value list contains all available values inside the list picker. Users can select all values at once by tapping the “Select All” button.

*Value List 13 (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-13-6614200d.png -->

*"Selected” value list and “All” value list (left) and multiple value lists with custom sections (right)*

### Selection View

There are two options a list picker selection view can be displayed. Depending on the size and nature of the value list, choose the option that best fits your app’s use case. If the value list is large, the half-screen view can be expanded to the full-screen view naturally while the user scrolls.

#### Half-Screen View (Default)

The half-screen view is a modal bottom sheet that occupies half of the screen height and overlays the background. It’s best used when the value list is expected to be short and simple, for example, such as when it contains only three to six values.

#### Full-Screen View

The full-screen view occupies the full screen height like a page. When the value list is expected to be long or unknown, choosing the full-screen view will help users to browse.

*Half-screen view (left) and full-screen view (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-14-d875f97e.png -->

*Half-screen view (left) and full-screen view (right)*

## Adaptive Design

The selection view adapts to different screen sizes. On compact windows, the list picker selection view appears as a bottom sheet. On medium or expanded windows, the list picker selection view appears as a dialog. The other features remain the same on all window size classes.

*List picker selection view on a compact (left) and medium/expanded screen (right) (image omitted)* <!-- offline: ../../../media/list-picker-form-cell-15-9021ec97.png -->

*List picker selection view on a compact (left) and medium/expanded screen (right)*

## Resources

Development: [List Picker](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/list-picker.html), [GenericListPickerFormCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/generic-listpicker-formcell.html)

SAP Fiori for iOS: [List Picker Form Cell](https://www.sap.com/design-system/fiori-design-ios/components/input-and-selection/list-picker)
