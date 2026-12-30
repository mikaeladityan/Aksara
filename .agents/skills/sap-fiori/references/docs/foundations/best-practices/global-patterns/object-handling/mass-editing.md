# Object Handling – Mass Edit

**Info:**

For mass edit in SAP S/4HANA, use the Smart Multi Edit Container (SAPUI5 samples). See the design decision.

## Intro

Mass editing allows users to **simultaneously** change multiple objects that share the same editable properties.

## Usage

### Use mass editing if:

- Users need to change one or more values for multiple objects.
- The objects share the same editable properties, such as *Product Category* and *Status*.

### Do not use mass editing if:

- The objects do not share any of the same editable properties.

## Components

Mass editing is done in a [dialog](../../../../ui-elements/dialog.md) containing [combo boxes](../../../../ui-elements/combo-box.md) and [select controls](../../../../ui-elements/select.md).

The select control restricts the user to a predefined set of values. Additionally, the combo box allows the user to enter a custom value.

## Behavior and Interaction

Users will typically select multiple objects from a list or table and press the *Edit* button. This triggers a modal view dialog containing a select control or combo box for each visible column in the table.

All the existing values are listed alphabetically in the dropdown menu without duplicates. Selecting a value or entering a new one overwrites *all* the existing values.

In the example below, the user’s task is to make everyone’s salary the same.

The preselected option in the select control or combo field depends on the existing values in the table column:

- If the values are different, \< *Keep Values* \>.
- If the values are all identical, that specific value is preselected.
- If a column contains no existing values, the option *\< Leave Blank \>* is preselected.

If it’s technically possible, the option *\< Clear Values \>* is available in the dropdown list to remove all the values in a column.

If a dialog can be used to enter a new value, the option *\< Use Value Help \>* or \< *Use Select Dialog* \> will be displayed in the dropdown list.

**Info:**

We are currently working on a detailed end-to-end flow for mass editing, which will include message handling for any items that can’t be processed. The guidelines will be updated in due course.

## Guidelines

The examples below illustrate how to “translate” controls into their mass editing equivalent.

### Checkbox

*Image: Checkboxes*

*Image: Checkboxes – Editing*

#### Control

Select

#### Preset Entries

Mixed choices: *\< Keep Values \>*

All checked: *Yes*

All unchecked: *No*

### Composite Fields

*Image: Composite fields*

*Image: Composite fields – Editing*

#### Control

Combo box/Select (depending on use case)

#### Preset Entries

See respective control in the list above.

### Date Picker

*Image: Date picker*

*Image: Date picker – Editing (1)*

*Image: Date picker – Editing (2)*

#### Control

1. A) Select (if users are only allowed to pick a date from a predefined list)\
   List all allowed dates beneath the standard actions.
2. B) Combo box (if users are allowed to pick any date)\
   Right above the list of dates from the object, offer another selection\
   *\< Select New Date \>*.
3. Dialog with calendar control inside\
   Selecting a date and clicking OK closes the dialog and populates the combo box with that date.

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

No values: *\< Leave Blank \>*

### Input (any characters allowed)

*Image: Input (all characters)*

*Image: Input (all characters) – Editing*

#### Control

Combo box

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

No values: *\< Leave Blank \>*

### Input (restricted to specific characters, such as numbers)

*Image: Input (restricted characters)*

*Image: Input (restricted characters) – Editing*

#### Control

Combo box

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

No values: *\< Leave Blank \>*

**Hint:**

In this case, use a combo box even though only certain characters are allowed. This is necessary to make the topmost entries *\< Keep Existing Values \>* and *\< Leave Blank \>* work and allow the user to select them via text input.

:icon-message-warning Be sure to validate the entry when the field loses focus or the user presses the ENTER key.

### Input (with value help or select dialog)

*Image: Input (value help)*

*Image: Input (value help) – Editing*

#### Control

Combo box (Add *\< Use Value Help \>* or *\< Use Select Dialog \>* entry to trigger the respective dialog.)

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

No values: *\< Leave Blank \>*

*Image: Input (multi input)*

*Image: Input (multi input) – Editing*

### Radio Buttons

*Image: Radio buttons*

*Image: Radio buttons – Editing*

#### Control

Select

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

No values: *\< Leave Blank \>*

### Rating Indicator

*Image: Rating indicator*

*Image: Rating indicator – Editing*

#### Control

Select

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

No values: *\< Leave Blank \>*

### Segmented Button

*Image: Segmented buttons*

*Image: Segmented buttons – Editing*

#### Control

Select

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

### Slider

*Image: Slider*

*Image: Slider – Editing*

#### Control

Combo box / Select

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

**Info:**

Sliders potentially offer hundreds of values. These should not all be represented in the dropdown. Use a combo box and try to offer some appropriate presets as shown above and allow the user to enter other values (the user’s input needs to be validated).\
If your slider only has up to 10 steps, you can also use a select control and offer all possible values in the dropdown.

### Switch

*Image: Switch*

*Image: Switch – Editing*

#### Control

Select

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

If you use the semantic switch, make sure you provide suitably worded options for mass editing, like *On/Off* or *Yes/No*.

### Toggle Buttons

*Image: Toggle buttons*

*Image: Toggle buttons – Editing*

#### Control

Select

#### Preset Entries

Mixed choices: *\< Keep Values \>*

Identical choices: Use this choice as preset.

No values: *\< Leave Blank \>*

**Warning:**

Currently, mass editing is not supported for time selection, since the respective control has not yet been adapted.

### General Guidelines

- Provide mass editing in a dialog after the user selects multiple items from a list or table and presses the *Edit* button.
- Ensure that the option *\< Keep Values \>* is listed before the existing values in the dropdown menu.
- Ensure that the option *\< Leave Blank \>* is preselected if a column doesn’t contain any values.
- If it’s technically possible, you can provide the *\< Clear Values \>* option in the dropdown list to clear all the values in a column. However, do not make this option available if entering a value is mandatory.
- Include the option *\< Use Value Help \>* or *\< Use Select Dialog \>* if a [dialog](../../../../ui-elements/select-dialog.md#intro) or [value help](../../../../ui-elements/value-help-dialog.md#intro) can be used to pick a new value – just ensure that the previously selected value (or choice) is **restored** to the input field if the user presses *Cancel* in the value help dialog.
- If your application also allows the creation of objects, try to structure the create and mass edit screens similarly. This reduces the cognitive load for the end users. The same rule applies if your users have an additional SAP Fiori application for creating the object.
- If certain fields belong together semantically (such as *First Name/Last Name* or *City/ZIP Code*), arrange them in such a way that the user can recognize the connection.

### Special Characters (“\<” and “\>”)

Always use the entries *\< Keep Values \>* and *\< Leave Blank \>* as described in this guideline: They must start with “\<” followed by a blank space, and end with a blank space followed by “\>”.

These two characters have been chosen because they are not usually used in text form in objects.

In the unlikely event that these characters are already used by a customer, replace them with another set of unlikely special characters that are not used by this customer. However, you must still ensure that *\< Keep Values \>* and *\< Leave Blank \>* stay at the top as the first two entries.

## Related Links

#### Elements and Controls

- [Combo Box](../../../../ui-elements/combo-box.md) (guidelines)
- [Select](../../../../ui-elements/select.md) (guidelines)
