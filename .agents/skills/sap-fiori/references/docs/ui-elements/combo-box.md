# Combo Box

The combo box control allows users to select an item from a predefined list.

## Intro

The combo box control allows users to select an item from a predefined list.

The control provides an editable input field for filtering the list, and a dropdown menu with a list of the available options.

If the entries are not validated by the application, users can also enter custom values.

## Usage

### Use the combo box if:

- Users need to select a single item from a long list of items (minimum 13, maximum 200 entries).
- The values of the option list are secondary information and do not need to be displayed right away.

### Do not use the combo box if:

- Users need to select from a list of two options, where one of the options can be implied as *on* and *off* or *yes* and *no*. Consider using a [switch](switch.md) control instead.
- Users need to pick one item from a small set of options with up to 12 entries. Consider using the [select](select.md) control instead.
- Users need to pick one item from a large set of options with more than 200 entries. Consider using the [input field](input-field.md) control with a [select dialog](select-dialog.md) or [value help dialog](value-help-dialog.md) instead.
- You need to display more than one attribute. Consider using the [input field](input-field.md) with [select dialog](select-dialog.md) or [value help dialog](value-help-dialog.md).
- Searching on multiple attributes is required. Consider using the [input field](input-field.md) with [select dialog](select-dialog.md) or [value help dialog](value-help-dialog.md).
- Your use cases require that all available options should be displayed right away without any user interaction. Consider using [radio buttons](radio-button.md) or a radio button group.

**Info:**

For more information on which selection control to choose, see the [selection control overview](../foundations/best-practices/ui-elements/which-selection-control-to-use.md).

## Responsiveness

### Size S

*Image: Size S*

### Size M

*Image: Size M*

### Size L

*Image: Size L*

Also see the section on [mobile handling](combo-box.md#mobile-handling) below.

## Components

### Title

A descriptive heading (1).

### Input Field

The input field (2) displays the selected value. Users can type any character to filter the option list.

### Dropdown Arrow

The dropdown menu’s arrow (3) collapses and expands the option list.

### Option List

The option list (4) contains a list of values (5) that users can choose from.

*Image: Size S*

*Image: Size M/L*

### Two-Column Layout

Use the combo box with a two-column layout if you need to display additional information for the selection options, such as currencies, country abbreviations, or system abbreviations.

Users can filter both columns simultaneously showing only matching entries.

*Image: Combo box with two-column layout*

### Grouping

You can group the items in the suggestion list by a specific attribute and separate them visually with a group header.

The group headers are not interactive.

*Image: Grouped suggestion list*

*Image: Grouped suggestion list \- Size S*

### Clear

You can add a :icon-decline(*Clear)* icon to the combo box (property: showClearIcon). The icon appears as soon as the combo box has a value. Clicking the *Clear* icon removes the value from the field.

If you offer the *Clear* icon, make sure that the combo box is wide enough to show the icon in addition to the value.

*Image: 'Clear' icon*

## Behavior and Interaction

### Select a Value

There are three ways to select an item from the list:

1. Select the item directly from the dropdown list.
2. Type the item into the input field.
3. Use the up and down arrows to navigate the list.

Clicking the input field places the cursor in the field (1). Clicking the arrow opens the option list (2). When the user starts typing, the list is filtered accordingly. The first item that starts with the characters entered is highlighted in the list and autocompleted in the input field (3). Up/down moves the highlight in the list and populates the value in the field (4). Selecting a value closes the list of options (5).

**Hint:**

With the showitems API, you can open the option list without having the dropdown arrow in a “pressed” state. Clicking the arrow again opens the full option list and changes the state to “pressed”. This allows you to show some items on focus and all items on click.

#### Autocomplete

When the first few letters are typed in the input field, the control performs autocomplete to help users to easily select one item from the option list.

**Warning:**

The typeahead input feature is not available on Android devices.

#### Choose from Option List

The option list displays all the available items the user can choose from. The selection is always highlighted. Selecting another option from the list moves the highlight to the newly selected option.

Clicking the arrow opens the option list below the field. If there is not enough space, the list is displayed above the input field.

*Image: Selecting a value*

### Filtering the Option List

When the user starts typing in the input field, the option list is filtered. Only items that match the characters entered are shown in the dropdown list. The default filtering method is “starts with per term”, which matches the beginning of each word in an item’s text.

In addition, application developers can set a custom filtering method “starts with” or “contains” (method: setFilterFunction). The “starts with” approach filters only for items where the beginning of the label matches the query entered. The “Contains” approach searches the full label for a match.

As a visual hint for the user, the matched characters are highlighted in the option list items. The highlighting works on the basis of “starts with per term”, regardless of the filtering method.

If the filtered option list contains items that start with the characters entered by the user, the first matching, unselected item is autocompleted in the input field.

*Image: Combo box \- Default filtering and autocomplete*

*Image: Combo box \- Default filtering in both columns and autocomplete*

### Auto-Resize

The width of the option list adapts to its content. The minimum width is the input field plus the dropdown arrow. The maximum width is the part of the screen furthest to the right. If the option list content requires even more width, entries become truncated.

*Image: Option list – Minimum width*

*Image: Option list adapts to long entries*

### Mobile Handling

The user can enter text into the input field (supported by autocompletion). Clicking the dropdown arrow of the combo box (1) opens in a full-screen dialog (2). The user can now modify the selected entry by clicking the input field of the combo box. The mobile keyboard is then displayed, and the user can begin to enter a new term to filter the option list, also supported by autocompletion (3). The option list closes when the user clicks the *OK* button at the bottom of the list (4) or selects an item in the list (5).

**Info:**

For information on how to manage leading and trailing white space (blanks) when copying and pasting text into input controls, please see [removing leading and trailing white space](../foundations/best-practices/ui-elements/formatting/leading-trailing-blank-removal.md).

## Styles

A combo box has different styles for its different states. Here are some examples:

*Image: Unselected*

*Image: Unselected with predefined placeholder*

*Image: Unselected on hover*

*Image: Arrow on hover*

*Image: Focus*

*Image: Expanded*

*Image: Autocomplete*

The combo box offers four value states:

- Error
- Warning
- Success
- Information

For error, warning, and information states, you can show an additional value state text message when the focus is on the combo box. The message can either be a plain text or a [formatted text](formatted-text.md).

For more guidance on when to use which state, see How to Use Semantic Colors.

*Image: Error*

*Image: Warning*

*Image: Success*

*Image: Information*

*Image: Warning message with long, wrapping text*

For more information on how to use the different semantic states of the control, see How to Use Semantic Colors.

## Guidelines

### Label

The combo box control can be displayed with or without a label. If the field is attached to another field, you do not need to define a second label. For more information, see the article on how to use [labels](label.md) in SAP Fiori.

### Placeholder

Do not use the placeholder attribute as an alternative to a label. This is important because the placeholder text is overwritten as soon as the form is filled out. Labels are necessary to indicate the meaning of the form fields when the placeholders are no longer visible. Show a placeholder only if the user needs a hint on data entry. Do not repeat the content of the label. A hint could be a sample value or a brief description of the expected format. Read more about how to use [placeholders](input-field.md).

### Option List

The option list contains text values only. Keep the text values short because the list is represented using only single lines. Values that are too long might be truncated.

If you need to express that none of the selection options are selected, show a blank input field. Define a default selection whenever possible.

Don’t [disable](../foundations/best-practices/ui-elements/ui-element-states.md#disabled) items in the option list. If an item can’t be selected, hide it.

### Sorting

We recommend sorting options alphabetically to help users find the right option quickly. For more sorting rules, check out the guidelines for the [select](select.md) control.

### Width

You can adjust the width of the option list to some extent.

The combo box control is usually used in [forms](form.md), where the width is determined by the form element or container in which the combo box control is embedded. Therefore, we do not recommend defining a fixed width, but rather working with proper layout containers that have a defined width, such as the following properties: “form”, “simpleform”, “responsivegridlayout”, and “layoutdata” .

If you need to restrict the width to a defined value, set the width accordingly.

Keep in mind that there is no horizontal scrolling in the option list. Entries in the list that are too long become truncated and users may not be able to read them.

If localized text is not an issue, consider using a smaller width.

### Unit of Measurement

You can use the layout options of the [form](form.md) to add the unit of measurement (UoM) after the combo box control. Apps can use the [label-field ratio](form.md) to show the UoM after the field. However, you must make sure that the UoM is properly visualized and doesn’t wrap to the next row.

**Hint:**

For accessibility purposes, you can use ariaDescribedBy from the input control.

## Properties

### Selection

When you select a value, there are two events:

- **Change:** Occurs when the text in the input field is changed and the focus leaves the input field or the user presses the Enter key.
- **Selection change:** Occurs when the user types something that matches an item in the list; also when the user clicks a list box item, or when navigating via keyboard.

## Resources

#### Elements and Controls

- [Select](select.md) (guidelines)
- [Multi-Combo Box](multi-combobox.md) (guidelines)
- [Input Field](input-field.md) (guidelines)
- [Form](form.md) (guidelines)
- [Radio Button](radio-button.md) (guidelines)
- [Checkbox](checkbox.md) (guidelines)
- [Switch](switch.md) (guidelines)
