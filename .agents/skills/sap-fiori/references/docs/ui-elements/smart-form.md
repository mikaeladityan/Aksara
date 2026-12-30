# Smart Form

The smart form control creates a form. If used with smart fields, the smart form provides both read-only and editable views, and OData annotations for the smart fields are taken into account.

## Intro

The smart form control creates a [form](form.md). If used with [smart fields](smart-field.md), the smart form provides both read-only and editable views, and OData annotations for the smart fields are taken into account. The smart form also provides a [toolbar](toolbar-overview.md) with a [title](title.md).

## When to Use

### Use the smart form if:

- You use an OData service for your app (OData version 2 only).
- You are using only (or primarily) [smart fields](smart-field.md) inside your [form](form.md). In this case, the smart form is faster to implement.

### Do not use the smart form if:

- You use a different technology to OData version 2\. Use the [form or simple form](form.md).
- You need several other controls in your form that are not provided by the [smart field](smart-field.md), such as [buttons](button.md), [progress indicators](progress-indicator.md), or [sliders](slider.md). In this case, use the form or simple form.
- You just want to display a few fields within a very strict layout (such as in the [object page header facets](../page-types/floorplans/object-page.md#dynamic-page-header-mandatory)). In this case, use layout containers for placing the controls.
- You want to place several [input fields](input-field.md) in one column of the [responsive table](responsive-table.md). In this case, use layout containers for placing the controls.

## Components

The smart form consists of a [toolbar](toolbar-overview.md) and a [form](form.md).

### Toolbar

The following options are provided:

1. Expand/collapse button
2. Title
3. App-specific actions

#### Expand/Collapse Button

The expand/collapse [button](button.md) is optional (properties: expandable,\
expanded). It shows or hides the [form](form.md).

*Image: Expanded smart form*

*Image: Collapsed smart form*

**Guideline:**

- Do not use the expand/collapse button in object pages.
- Even in other places, it is not usually recommended.

#### Title

The [title](title.md) is optional (property: title).

#### App-Specific Actions

App-specific actions can only be added using a custom [toolbar](form.md) (aggregation: customToolbar).

**Guideline:**

For custom actions, follow the guidelines for [object handling](../foundations/best-practices/global-patterns/object-handling/manage-objects.md).

**Hint:**

The smart form can add its [title](title.md) to the custom toolbar.

### Form

The form consists of form groups (sap.ui.comp.smartform.Group) and a [layout](form.md#column-layout).

#### Form Groups

Each form group comes with:

- A [title](title.md)
- One or several form elements and/or semantic form elements

Form elements (sap.ui.comp.smartform.GroupElement) consist of a [label](label.md) and one or several UI elements. If [smart fields](smart-field.md) are used, the label is automatically provided by the corresponding metadata. If more than one smart field is used, define which label to display (GroupElement, property: elementForLabel).

The semantic form element (sap.ui.comp.smartform.SemanticGroupSlement) provides additional support when more than one control is attached to a single label. In display mode, the corresponding [texts](text.md) are displayed as a single value and therefore use less space. You can define a delimiter, which is shown between the fields.

*Image: A semantic form element in edit mode*

*Image: The same semantic form element in display mode*

**Guideline:**

When using more than one control in a form element, consider the semantic form element. In most cases, it will be the better choice.

**Hint:**

- Ideally, use only [smart fields](smart-field.md).
- If this is not possible, use [only controls](form.md#components) that implement the IFormContent interface. Other controls could damage the visual layout, keyboard support, and screen reader support.

#### Layout

The layout defines how the form groups and form elements are placed on the screen, depending on the available width (aggregation: layout). There are two layout options: [column layout](form.md#column-layout) and [responsive grid layout](form.md#responsive-grid-layout).

**Guideline:**

- Always use the [column layout](form.md#column-layout).
- If using a smart form on an object page, [additional guidelines](../page-types/floorplans/object-page.md#forms-within-the-object-page) apply.

## Behavior and Interaction

### Display and Edit Mode

In display mode, the line height for each row is reduced (property: editable). This results in less white space between two lines of text. This setting is passed to all [smart fields](smart-field.md) inside the smart form, which then also switch automatically.

**Hint:**

Controls other than the smart field need to be adapted manually.

### Validation

The smart form offers two validation modes: standard and asynchronous (property: validationMode). The standard validation mode works only for [smart fields](smart-field.md) and only with synchronous validation.

**Hint:**

Always use the asynchronous mode: it works for all form elements, not only for [smart fields](smart-field.md).

## Responsiveness

The smart form acts exactly like the embedded controls. For details, see:

- [Overflow Toolbar](label.md)
- [Form / Simple Form](form.md)
- [Smart Field](smart-field.md)

*Image: Size S*

*Image: Size M*

*Image: Size L*

*Image: Size XL*

## Example

*Image: Smart form in edit mode*

*Image: The same smart form in display mode*

## Top Tips

- Use [smart fields](smart-field.md) wherever it makes sense.
- Use the [column layout](form.md#column-layout).
- When using one [label](label.md) for several controls, consider the semantic form element.

## Properties

The following properties are available for sap.ui.comp.smartform.SmartForm:

- The property: checkButton adds a button labeled *Check* to the toolbar. The button triggers front-end validation on available smart fields. Do not use it. Follow the guidelines for form field validation instead.
- The property: editToggable adds an icon-only button to the toolbar, which switches the editable property. Do not use it. Follow the guidelines for object handling instead.
- The property: entityType is used for key user adaptations.
- The property: flexEnabled is used for key user adaptations.
- The property: horizontalLayoutGroupElementMinWidth only works with the horizontal layout, which is deprecated. Do not use it. Use the column layout instead.
- The property: ignoredFields is used for key user adaptations.
- The property: importance hides all smart fields with lower importance. Do not use it.
- The property: useHorizontalLayout only works with the horizontal layout, which is deprecated. Use the column layout instead.

The following properties are available for sap.ui.comp.smartform.Group:

- The property: horizontalLayoutGroupElementMinWidth only works with the horizontal layout, which is deprecated. Use the column layout instead.
- The property: label is deprecated. Use the aggregation: title instead.
- The property: useHorizontalLayout only works with the horizontal layout, which is deprecated. Use the column layout instead.
- The aggregation: layout is deprecated. Use the aggregation: layoutData instead.

## Related Links

#### Elements and Controls

- [Form / Simple Form](form.md) (guidelines)
- [Smart Field](smart-field.md) (guidelines)
- [Toolbar Overview](toolbar-overview.md) (guidelines)
- [Object Handling](../foundations/best-practices/global-patterns/object-handling/manage-objects.md) (guidelines)
- [Object Page Floorplan](../page-types/floorplans/object-page.md) (guidelines)
