# Smart Field

The smart field creates different user input controls and their read-only equivalents based on an OData (Open Data Protocol) service and its annotations.

## Intro

The smart field creates different user input controls and their read-only equivalents based on an OData (Open Data Protocol) service and its annotations. It comes with additional built-in features, such as [autocomplete and suggestions](input-field.md), [value help dialog](value-help-dialog.md), [recently used and recommended values](input-field.md), [validation](form-field-validation.md), and [message handling](../foundations/best-practices/global-patterns/messaging/messaging.md).

**Info:**

The smart field is only available for OData version 2\.

## When to Use

### Use the smart field if:

- You use an OData service for your app (OData version 2 only).
- The feature set of the smart field fits your app. In this case, the smart field is faster to implement.
- You use the [smart table](smart-table.md) and your app is not performance-critical. The smart field offers more flexibility than the controls provided directly by the [smart table](smart-table.md), especially for editing.
- You use a smart form.

### Do not use the smart field if:

- You use a different technology to OData version 2\. Use the corresponding controls directly.
- You need a different control for entering or displaying data, such as [multi input](multiinput.md), a [multi combo box](multi-combobox.md), [step input](step-input.md), a [radio button](radio-button.md), or a [title](title.md). In this case, use the corresponding control directly.
- You need a different dialog for offering value help, such as the [select dialog](select-dialog.md) or [table select dialog](table-select-dialog.md).
- You use the [smart table](smart-table.md) and your app is performance-critical. In this case, the controls offered directly by the [smart table](smart-table.md) offer less flexibility but better performance.

## Components

The smart field consists of a basic UI element and an optional label. The following UI elements are available:

Edit mode:

- One or two [input fields](input-field.md) (with or without a [value help dialog](value-help-dialog.md))
- [Select](select.md)
- [Combo box](combo-box.md)
- [Text area](text-area.md)
- [Checkbox](checkbox.md)
- [Date picker](date-picker.md)
- [Date/time picker](datetime-picker.md)
- [Time picker](time-picker.md)

Display mode:

- [Text](text.md)
- Object identifier
- Object number
- Object status
- [Link](link.md)
- [Smart link](smart-link.md)

For details, see the corresponding guideline topics.

### User Input Control

The smart field chooses the control automatically based on the data type (Edm type) and annotations of the OData service and additional properties. The following controls are used:

|  | Read-Only | Edit | Edm Types / Annotations / Properties | Comment |
|---|---|---|---|---|
| Single-line text | Text | Input field | Edm.String<br>Configuration: controlType, value: input |  |
| Combo box | Edm.String<br>Configuration: controlType, value: dropDownList |  |  |  |
| Select | Edm.String<br>Configuration: controlType, value: selection |  |  |  |
| Multi-line text | Text | Text area | Edm.String<br>MultiLineText |  |
| Decimal numbers | Text<br>Object number | One or two input fields<br>(for number and unit) | Edm.Int16, Edm.Int32, Edm.Int64,<br>Edm.SByte, Edm.Byte,<br>Edm.Single, Edm.Float, Edm.Double,<br>Edm.Decimal<br>Precision, Scale |  |
| Status information | Object status |  | Edm.String<br>criticality, criticalityRepresentationType |  |
| Text and ID | Text<br>Object identifier<br>Object status | Input field | TextArrangement<br>controlProposal<br>displayBehavior<br>textInEditModeSource, sap:text,<br>fetchValueListReadOnly | The following patterns can be selected via displayBehavior:<br>• Text (ID)<br>• ID (Text)<br>• Text<br>• ID |
| Links<br>(with/without quick view) | Link<br>Smart link |  | Edm.String<br>IsURL, url<br>semanticObjectController |  |
| Dates | Text | Date picker | Edm.DateTime<br>sap:display-format=”Date”<br>IsCalendarDate<br>Configuration: controlType |  |
| Dates and times | Text | Date/time picker | Edm.DateTime<br>Edm.DateTimeOffset |  |
| Times | Text | Time picker | Edm.Time |  |
| Fiscal periods | Text | Input field | IsFiscalYear, IsFiscalPeriod,<br>IsFiscalYearPeriod,<br>IsFiscalQuarter, IsFiscalYearQuarter,<br>IsFiscalWeek, IsFiscalYearWeek,<br>IsDayOfFiscalYear |  |
| Amounts with currencies | Text | One or two input fields | ISOCurrency or sap:unit with sap:semantics=”currency-code” |  |
| Phone numbers | Text | Input field | IsPhoneNumber |  |
| Email | Text | Input field | IsEmailAddress |  |
| Boolean | Checkbox | Checkbox | Edm.Boolean |  |
| Text | Combo box | Edm.Boolean<br>valueList<br>displayBehavior | The text in display mode can be influenced via displayBehavior:<br>• Yes/No<br>• True/False<br>• On/Off |  |

**Guideline:**

- Set a default value whenever appropriate (annotation: text, property: value).
- To show a static unit of measurement, use a description (annotation: text).
- To display a text and ID in the same place, use the format *Text (ID)* wherever possible. Use another format only if displaying the text doesn’t make any sense. Be careful when using the text arrangement options in [tables](../foundations/best-practices/ui-elements/tables/table-overview.md): end users will only be able to sort, group, or filter based on the ID, even if the ID isn’t visible.
- If you are not using the smart field within a smart form or [smart table](smart-table.md), label the smart field with a smart label (annotation: label, properties: textLabel, showLabel). The standard [label](label.md) doesn’t know the inner structure of a smart field.
- You can set a [tooltip](../foundations/best-practices/ui-elements/using-tooltips.md) (annotation: QuickInfo), but this should usually be avoided. See [Using Tooltips](../foundations/best-practices/ui-elements/using-tooltips.md).
- If data entry is expected in a specific format, set a [placeholder](input-field.md#placeholder) (property: Placeholder).

**Hint:**

Performance: Using the TextArrangement annotation to display both the text and ID (in any order) triggers two requests to the back end.

## Behavior and Interaction

### Context

You can use the smart field in different contexts\
(property: controlContext):

- Standalone
- Within a [form](form.md) (depending on the form layout)
- Within a [table](../foundations/best-practices/ui-elements/tables/table-overview.md) (depending on the table type)

The context influences:

- Labels: In most cases, forms provide the label automatically.
- Empty values in display mode: In [forms](form.md), empty values are shown as a dash. In [tables](../foundations/best-practices/ui-elements/tables/table-overview.md), the field remains blank. In popins, empty values are shown as a dash because the popin is similar to a form in a table.
- How units of measurement are displayed

**Guideline:**

- If the width is not handled by the context, set a meaningful width for the smart field, based on the expected data (property: Width).
- If you use a “standalone” smart field in a form-like arrangement, use a dash to show an empty value in display mode.

### Switching Between Edit and Display Mode

Switching between edit and display mode can be controlled manually (annotation: FieldControl, property: editable) or automatically by the containing smart form or [smart table](smart-table.md) (property: contextEditable).

*Image: Smart field as a select with 'required' indicator in edit mode*

*Image: The same smart field in display mode*

**Guideline:**

- Define which fields should be editable (annotations: updateable, creatable, updateable-path, InsertRestrictions, UpdateRestrictions, computed, immutable, fieldControl, fieldControlType).
- For fields with a unit of measurement, define whether the unit of measurement is editable or static (annotation: FieldControl, property: uomEditable).
- Make sure that the full text is shown in display mode (property: wrapping), unless this is handled differently for the corresponding context (for example, see guidelines for content in the [grid table](grid-table.md#truncation)).
- When you display the text and ID, the smart field automatically displays both values in display mode, but only the ID in edit mode (annotation: TextArrangement). In most cases, it makes sense to also display both values in edit mode (annotation: sap:text, property: textInEditModeSource, aggregation: Configuration with property: displayBehavior).

### Suggestions and Value Help

You can enable [suggestions](input-field.md) for controls that offer this feature (property: showSuggestions). The list of suggestible values must be provided (annotation: ValueList or ValueListWithFixedValues only for Edm.String, property: entitySet). This list can contain several attributes and is also used for the [value help dialog](value-help-dialog.md). You can restrict the number of attributes from this list to be shown as [suggestions](input-field.md), while all attributes are shown within the [value help dialog](value-help-dialog.md).

[Autocomplete](input-field.md) is enabled automatically.

For input fields, the [value help dialog](value-help-dialog.md) is also created automatically. Hide it if it is not needed (property: showValueHelp). The [table](../foundations/best-practices/ui-elements/tables/table-overview.md) in the [value help dialog](value-help-dialog.md) can be filled with initial content (annotation: ValueList, property: fetchValues, sap.ui.comp.smartfield.Configuration, property: preventInitialDataFetchInValueHelpDialog)

Both the [value help dialog](value-help-dialog.md) and the [suggestion](input-field.md) list can be prefiltered (annotation: ValueList, property: valueListParameterIn). The selected items can be used to prefilter other fields (annotation: ValueList, property: ValueListParameterOut). The corresponding filter settings are visible. “Invisible” prefiltering is also supported. To use this option, provide the exact matching filter value (Common.ValueListParameterConstant).

If a value has been entered in the smart field, this value is transferred to the search field of the value help dialog automatically. In the value help dialog, individual values can be valid, deprecated, or revoked. Revoked values are hidden from the value help (annotation: IsConfigurationDeprecationCode).

The following controls are used to offer suggestions or value help:

- A fixed value list leads to a [combo box](combo-box.md) or [select](select.md), depending on the control configuration.
- A non-fixed value list leads to an [input field](input-field.md) with a [value help dialog](value-help-dialog.md).

*Image: Smart field as a combo box*

*Image: Smart field as an input field with suggestions, auto complete, and a value help button*

*Image: The automatically generated value help dialog for the same smart field*

### Recently Used Values

[Input fields](input-field.md), [combo boxes](combo-box.md), and [selects](select.md) can provide up to five [recently used values](input-field.md) automatically on focus if suggestions or value help are available. This can be turned on or off per field (property: historyEnabled). Recently used values are shown by default for [input fields](input-field.md), but not for [combo boxes](combo-box.md) and [selects](select.md).

**Guideline:**

Do not show recently used values for a field if:

- There are only a small number of options.
- The field contains personal sensitive data (annotation: IsPotentiallySensitive).
- It is unlikely that the same values will be selected again and again.

### Recommended Values

In addition to recently used values, a smart field can show recommended values (annotation: RecommendationState).

The corresponding smart field is highlighted and/or prefilled:

- If no recommendation is available or the current user input matches the recommendation, the smart field is shown in the default state.
- If a recommendation is available and there is no user input, the smart field is shown in the information state.
- If a recommendation is available and it differs from the current user input, the smart field is displayed in the warning state.

The recommended values are shown as soon as the user focuses on the smart field.

### Validation

The smart field offers the following validations automatically:

- Validation for [required](../foundations/best-practices/ui-elements/ui-element-states.md#required) fields: This can be done on the client or server side (property: clientSideMandatoryCheck, annotation: Nullable).
- Validation for a group of fields: Validation is triggered when the focus moves outside a **group** of fields, rather than when a single field loses the focus. A group is defined by all smart fields that share the same field group ID (property: fieldGroupIds).
- Validation for the maximum length of user input: Validation is triggered when a field loses the focus or the ENTER key is pressed (property: maxLength).
- Validation for [combo boxes](combo-box.md): Checks if the value entered is available in the dropdown list (property: fixedValueListValidationEnabled).

The validation result is indicated by a [value state](../foundations/best-practices/ui-elements/ui-element-states.md#value-states) (property: showValueStateMessage).

When the user edits a smart field showing a text and ID, you can allow any kind of input to avoid unnecessary validation issues (annotation: ValueListNoValidation).

Examples:

- Allowing the user to enter additional values (which are not in the suggestion list)
- Typing a text instead of an ID to filter down the suggestion list
- Using the smart field in a [draft](../foundations/best-practices/global-patterns/object-handling/draft-handling.md)

*Image: Automatic validation*

### IDs

The smart field offers automatic validation for number-only ID fields (annotations: IsDigitSequence or sap:display-format="NonNegative"):

- It checks for non-negative numbers.
- It shows values containing only “0” digits as empty.
- It does not show leading zeros.

### Units

For decimal number fields and for fields that show an amount with a currency, you can add a unit of measure (annotations: unit, sap-unit with sap:semantics="unit-of-measure" or sap:semantics="currency-code", property: uomVisible). In display mode, the unit is added to the corresponding number. In edit mode, the unit is shown either as text or, if editable, as a second input field (properties: uomEditable, uomEnabled).

*Image: Smart field showing an amount with a currency in display mode*

*Image: The same smart field in display mode*

### Sensitive Data

Sensitive data, such as passwords, can be masked. The text is then replaced with asterisks (annotations: IsPotentiallySensitive, masked).

### Capitalizing Text Input

Text input can be capitalized automatically (property: IsUpperCase).

### States

Smart fields support the following states (annotation: fieldControl):

- Editable or [display only](../foundations/best-practices/ui-elements/ui-element-states.md#display-only) (additional annotations: updateable, creatable, updatable-path, InsertRestrictions, UpdateRestrictions, property: editable)
- [Enabled](../foundations/best-practices/ui-elements/ui-element-states.md#enabled) or [disabled](../foundations/best-practices/ui-elements/ui-element-states.md#disabled)
- Visible or [hidden](../foundations/best-practices/ui-elements/ui-element-states.md#hidden) (additional annotations: property: visible, annotation: sap:visible)
- [Required](../foundations/best-practices/ui-elements/ui-element-states.md#required): If set, the smart field must contain a value when validated. This is indicated by an asterisk next to the corresponding label (additional annotation: Nullable, property: mandatory).

The following states for a unit of measurement can be set independently of the corresponding field:

- If editable, a unit of measurement can be [enabled](../foundations/best-practices/ui-elements/ui-element-states.md#enabled) or [disabled](../foundations/best-practices/ui-elements/ui-element-states.md#disabled) (property: uomEnabled)
- The unit of measurement can be visible or [hidden](../foundations/best-practices/ui-elements/ui-element-states.md#hidden) (property: uomVisible)

**Hint:**

In the SAPUI5 SDK API Reference for the smart field, the [display only](../foundations/best-practices/ui-elements/ui-element-states.md#display-only) state is referred to as [read only](../foundations/best-practices/ui-elements/ui-element-states.md#read-only).

### Dependencies between Smart Fields

If the content of a smart field is changed, you can trigger additional changes to other fields on the UI (annotation: SideEffects).

### Content Alignment

You can change the horizontal alignment of the text within any kind of input field (property: textAlign).

**Guideline:**

Follow the alignment rules for the respective context ([responsive table](responsive-table.md#horizontal-content-alignment), other [tables](grid-table.md#content-alignment), [form](form.md#guidelines)). If you are using the standalone option for the smart field (without a context), apply the rules for the corresponding input fields.

## Responsiveness

The smart field acts exactly like the embedded controls. For details see:

- [Text](text.md#responsiveness)
- [Object display components](object-display-elements.md#responsiveness)
- [Link](link.md#responsiveness)
- [Smart link](smart-link.md#responsiveness)
- [Input field](input-field.md#responsiveness)
- [Select](select.md#responsiveness)
- [Combo box](combo-box.md#responsiveness)
- [Date picker](date-picker.md#responsiveness)
- [Date/time picker](datetime-picker.md#responsiveness)
- [Text area](text-area.md)
- [Checkbox](checkbox.md#responsiveness)

## Top Tips

- Always label a smart field if it is not inside a [table](smart-table.md) context.
- Use [suggestions with autocomplete](input-field.md) whenever possible and meaningful.

  - Do not show suggestions if there are only a few choices.
  - Use recently used values as appropriate.
  - Reduce the number of attributes shown in the [suggestion](input-field.md) list to a maximum of 4 or 5\.
- Make use of [validation](form-field-validation.md) features.

## Properties

The following properties, aggregations, and associations are available for sap.ui.comp.smartfield.SmartField:

- The property: expandNavigationProperties is deprecated. Do not use it.
- The property: importance hides the field if the smart field is placed in a smart form, depending on the importance setting of the smart form. End users have no possibility to show the corresponding fields again. Do not use this property.
- The property: jsontype is deprecated. Do not use it.
- The property: name is used in HTML forms that send data to the server via “Submit”.
- The property: uomEditState is for internal use only. Do not use it.
- The property: proposedControl is deprecated. Do not use it.
- The property: textDirection provides support for reading directions in different locales.
- The aggregation: controlProposal is deprecated. Do not use it.
- The association: ariaLabelledBy can be used for linking additional labels to the smart field.

## Related Links

#### Elements and Controls

- [Text](text.md) (guidelines)
- [Object Display Components](object-display-elements.md) (guidelines)
- [Link](link.md) (guidelines)
- [Input Field](input-field.md) (guidelines)
- [Select](select.md) (guidelines)
- [Combo Box](combo-box.md) (guidelines)
- [Date Picker](date-picker.md) (guidelines)
- [Date/Time Picker](datetime-picker.md) (guidelines)
- [Time Picker](time-picker.md) (guidelines)
- [Text Area](text-area.md) (guidelines)
- [Checkbox](checkbox.md) (guidelines)
- [Smart Link](smart-link.md) (guidelines)
