# Label

A label is the name or title of a control or group of related controls.

## Intro

A label is the name or title of a control or group of related controls.

Every field needs a label. If you use one label for a group of fields, use a [combined label](form.md#guidelines) and [invisible text](invisible-text.md) to label the single fields.

*Label 'Name'*

## When to Use

**Do**

Use the label control if:

- You need a label for a control.
- Always use labels for form controls.

**Don't**

Don’t use the label control if:

- You want to insert a heading in the column header of a table.
- You want to use it as an alternative for the [text control](text.md). Do not use the label control to display the data (for example, in display-only forms).

## Anatomy

1. **Text:** Describes the data displayed or expected in the corresponding component or group of components.
2. **Asterisk (optional):** The asterisk (\*) indicates that user input is required.
3. **Colon:** The colon (:) follows the label text.

*Anatomy of the label control*

## Types

The default label does not include the optional "Required" indicator, allowing the user to proceed without providing input in the corresponding field or fields.

### Optional Fields

The label indicates whether an entry is optional or mandatory (“required”) in edit mode.

*Label for optional fields in edit and view mode*

### Required Fields

If a field is required, an asterisk is shown after the label text. The asterisk is only visible in edit mode, and not in display mode.

*Label for required fields in edit and view mode*

**Hint:**

To indicate that a field is required, set the required property to true.

## Label Placement

In forms, you can place the label above the field value (recommended), or right-align the label next to the field value. For more information, see [Label Alignment](form.md#label-alignment).

The position of a label can depend on the screen size. For example, the labels in a form can appear next to the input fields on larger screens, but move above the input fields when the screen size is reduced.

*Labels next to the field and labels above the field (recommended)*

## Styles

For better differentiation of labels and values, labels are displayed differently in a display-only environment than in an editable environment.

### Wrapping

Automatic wrap only applies to labels within [forms](form.md) to avoid truncation.

Do not use wrapping to enable long labels. Instead, keep your labels short: a label is **not** a help text. It must be meaningful, succinct, short, and descriptive. For more information about the responsive behavior of text, see [Wrapping and Truncating Text](../foundations/writing-and-wording/ux-writing/wrapping-and-truncating-text.md).

*Labels in a form (horizontal alignment)*

**Hint:**

The boolean wrapping property for the sap.m.Label control determines whether or not the text wraps.

**Note:** Only use this property in forms.

### Hyphenation

The label control also supports hyphenation for wrapped texts (property: wrappingtype = Hyphenated). Switching on hyphenation activates it for all languages that have hyphenation support.

## Guidelines

- Always use a label for form controls.
- Always set the vertical alignment for labels that display outside a form and flex box (property: VAlign). You can set the vertical alignment in [tables](../foundations/best-practices/ui-elements/tables/table-overview.md) and object page header facets, for example.
- Use title case for labels.
- Do not use a placeholder (input prompt) instead of a label. In certain cases, you can use a placeholder instead of a label to simplify the layout, such as in search fields. For more information, see [Search](search.md).
- You can display labels in bold text, but we recommend using the regular font weight.
- A label is not a help text: it must be meaningful, succinct, short, and descriptive.

Reserve space for translation. For more information, see UI Text Space Calculator.

## Localization

The label control supports left-to-right (LTR) and right-to-left (RTL) reading directions.

*Label – left-to-right*

*Label – right-to-left*

## Related Links

#### Elements and Controls

- [Form](form.md) (guidelines)
- [Text](text.md) (guidelines)
- [Wrapping and Truncating Text](../foundations/writing-and-wording/ux-writing/wrapping-and-truncating-text.md) (guidelines)
- [UI Text Guidelines for SAP Fiori Apps](../foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md) (guidelines)
- UI Text Space Calculator (guidelines)
