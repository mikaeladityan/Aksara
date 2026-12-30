# Form

A form is used to present data to the user and to allow users to enter data in a structured way.

## Intro

A form is used to present data to the user and to allow users to enter data in a structured way.

The form acts as a container for other components (such as labels, input fields, checkboxes, and sliders), which are structured in a specific layout.

*Image: Form \- display and edit views*

## When to Use

Do

Use the form:

- When you require data input from the user to collect information (for example, in a survey or application form).
- When the user can edit or enhance data that is already available.

Don't

Don’t use the form:

- For presenting and editing a set of repeating data. Use a [table](table-web-component.md) instead.

## Top Tips

- Order the form logically from a user’s perspective. For example, ask for a user’s name before asking them for their address.
- Group related information by using form and group titles.
- Try to arrange form groups (especially in size L and XL) in a way that the form:

  - Is easy to read and understand.
  - Does not contain too much white space (split groups if necessary).
- If an input element is in an error or warning state, provide a meaningful message for the user.
- If you display the unit of measurement after the input field, make sure that it’s properly visualized and doesn’t wrap to the next row.
- When the form is in edit view, right-align amounts to avoid gaps between the amount and the unit of measurement.
- When a form is in display view, left-align amounts to avoid large gaps between the labels and values.
- If the expected input isn’t obvious from the label alone, provide a brief placeholder (word or phrase) as a hint to help the user with data entry.

## Anatomy

### Structure

A form is structured into form containers. Each form container consists of form elements.

1. **Container**: The form is the top-level container component. It controls the content layout and the responsiveness.
2. **Group**: The form group enables grouping of the form content.
3. **Form item**: A pair of label and form field.

*Image: Structure of a single form container*

### Parts of a Form

A simple form consists of a header area and a content area with pairs of label and form field.

1. **Header area**: The header area is on top and displays a header text.
2. **Label**: The label of a single form item. It serves as the name of the input field.
3. **Value**: In display mode, the value is read only. In edit mode, a value can be added or edited.

*Image: Anatomy of a simple form*

## Commonly Used Components

The following components are typically placed in the form container:

- [Button](button.md) and [segmented button](segmented-button.md)
- [Checkbox](checkbox-web-component.md)
- File uploader
- [Icon](icon-web-component.md)
- Input components, such as the [combobox](combo-box-web-component.md), [multi-combobox](multi-combo-box-web-component.md), [date picker](date-picker.md), [date range picker](date-range-picker-web-component.md), [date/time picker](datetime-picker.md), [time picker](time-picker.md), [input](input-field.md), and [multi input](multi-input-web-component.md)
- [Progress indicator](progress-indicator-web-component.md)
- [Radio button](radio-button-web-component.md)
- [Rating indicator](rating-indicator-web-component.md)
- [Select](select-web-component.md)
- [Slider](slider.md)
- [Step input](step-input-web-component.md)
- [Switch](switch.md)
- [Text](text-web-component.md) and [text area](text-area-web-component.md)

## Types and Layouts

### Form Variants

#### Form with Custom Header

You can use a custom form header (for example, with additional buttons).

Simple form with custom header

#### Freestyle Form

The freestyle form gives you full control of the form and its elements.

Example of a freestyle form

### Layout Variants

#### Single Form on a Page

A single form can contain one or more groups.

*Image: Form with only one group and a header title*

*Image: Form with two groups and no header title*

**Guideline:**

- If a form contains only one group, don’t use a group title. Instead, use the form title.
- If the form is the only element on the page and if it has more than one group, you can use the group titles to capture the groups.

#### Multiple Forms on a Page

You can also use multiple forms on one page. Separate forms are more distinct visually than groups within a form.

*Image: Two forms on one page*

*Image: Two forms on one page, with form groups*

**Guideline:**

- For clearer group separation, use several forms on a page instead of a single form with multiple groups.
- Provide a meaningful title for each form.
- If needed, also use group titles within each form.

#### Default Layouts Per Size

Size S – 1 column by default.

Form in size S with 1 column

Size M – 1 column by default.

Form in size M with 1 column

Size L – 2 columns by default.

Form in size L with 2 columns

Size XL – 3 columns by default.

Form in size XL with 3 columns

#### Label-Value Alignment

You can align labels vertically or horizontally.

**Vertical alignment**: The vertically-aligned form best supports the reading flow and avoids unnecessary eye movements.

**Horizontal alignment**: If there is enough space, the label can be right-aligned next to the value.

*Image: Form \- vertical alignment*

*Image: Form \- horizontal alignment*

#### Form Group Span

Form groups can be distributed into one or more columns.

**Example:**\
Group *More Information* spans two columns.

*Image: Form group split into two columns*

#### Form Item Span

A form item can span several columns.

**Example:**\
Form item “Full Name” spans in two columns.

*Image: Form item spanning two columns*

## Features

### Label for Required Fields

The label of a required field is marked with an asterisk (\*).

The asterisk is visible in edit view only.

*Image: Required field marked with an asterisk (\*)*

### Empty State Indicator

If a form field doesn’t have a value, an empty state indicator is shown by default in read-only mode.

The indicator helps the user to better scan the form and perceive the field label and empty content as one unit.

If a field is empty in the edit view, there is no empty state indicator. The field is either empty or displays a placeholder text, if defined.

*Image: Empty state indicator in a form (display view)*

Empty state indicator is not visible in edit view

## Behavior and Interaction

The visual appearance of the form depends on the [component state](../foundations/interaction/states/interaction-foundations-component-states.md) of the form fields. As a result, three form views are possible: display, edit, and edit with read-only fields.

### Display View

The data is presented as label-value field pairs, without editable fields.

*Image: Form in display view*

### Edit View

The data is presented as label-input fields pairs, so users can enter or edit data.

*Image: Form in edit view*

### Edit View with Read-Only Fields

Some fields are editable, and some are not (shown in read-only state).

*Image: Form in edit view with read-only fields*

## Responsive Behavior

### Breakpoints

The form component reacts and changes its layout on predefined breakpoints. Depending on its size, the form content gets divided into one or more columns.

#### Distribution of Columns per Layout Size

| Size | Recommended | Default |  |  |
|---|---|---|---|---|
| S | 1 column | 1 column |  |  |
| M | Up to 3 columns | 1 column |  |  |
| L | Up to 3 columns | 2 columns |  |  |
| XL | Up to 6 columns | 3 columns |  |  |

### Content Columns

A single form group consists of 12 columns. These invisible columns help to distribute the content within a form group regardless of the number of columns that a form is using per layout.

For example, the content-columns help to define form item span and form item empty space.

Visual example of content columns per form group

#### Example

S1 M2 L3 XL6: 1 column for S, 2 columns for M, 3 columns for L, and 6 columns for XL.

Form with breakpoint – Size S

Form with breakpoint – Size M

Form with breakpoint – Size L

Form with breakpoint – Size XL

### Group Spreading

If a form contains more than one group, the group with the most items is wrapped with priority by default. In the XL example below, the *Contact* and *Address* groups each span two columns.

*Image: Form in size XL with 6 columns and groups that span 2 and 3 columns.*

Form in size XL with 6 columns and groups that span 2 and 3 columns

### Wrapping

To avoid text truncation, all values and labels within a form wrap by default.

*Image: Wrapped labels and texts in a form*

By default, form titles wrap.

Form titles wrap by default

### Alignment

If there isn’t enough space to show a horizontally-aligned form, the display switches to vertical alignment.

### Form Label Span

By default, the labels take 4/12 columns, leaving 8/12 parts for associated fields/values.

**Example:**\
The label takes 4 columns of the form, leaving 8 columns for the field.

Label-field distribution in a form

### Empty Span

Additional empty space can be defined for a form item. By default, empty space is visible.

**Example:**\
The proportion between the label, field/value, and the empty space is 4:7:1.

Proportion between label, field/value, and the empty space

## Globalization and Localization

The form can be rendered in left-to-right (LTR) or right-to-left (RTL) reading directions.

Form in LTR mode

Form in RTL mode

## Guidelines

### Optional Label

All fields that are not marked with the required label by default are considered optional in a form.\
In some cases, you might need to make such optional fields more distinguished than the required ones. To achieve that we recommend adding ‘(optional)’ at the end of the label. An item with ‘(optional)’ mark stands out more and indicates that the field is not required and does not need to be filled in by the user.

An item marked with ‘(optional)’ label

### Unit of Measurement

You can add the unit of measurement after certain input components. Examples of supported input controls include multi input, select, combobox, multi-combobox.

If you display the unit of measurement after the input component, make sure that it’s properly visualized and doesn’t wrap to the next row.

Example of a form with different units of measurement

## Related Links

#### Components

- [Checkbox](checkbox-web-component.md)
- [Input](input-field.md)
- [Label](label-web-component.md)
- [Radio Button](radio-button-web-component.md)
- [Text](text-web-component.md)
- [Text Area](text-area-web-component.md)
