# Radio Button

Radio buttons provide users with a set of mutually exclusive options.

## Usage

### Intro

Radio buttons provide users with a set of mutually exclusive options. They allow users to select only one option from two or more choices. Each option is represented by a radio button.

*Different radio button states – live examples*

### When to Use

Do

Use radio buttons:

- To choose quickly between at least two clearly distinct alternatives.
- For single-selection scenarios only.

Don't

Don’t use radio buttons:

- For multiple-selection scenarios. Use [checkboxes](checkbox-web-component.md) instead.
- To select list items.
- To offer more than 8 options. Use a dropdown box or list view instead.
- To offer only two mutually exclusive options. In this case, combine them into a single [checkbox](checkbox-web-component.md) or [toggle button](toggle-button.md). For example, use a checkbox for “I agree”.
- To offer options that are numbers with fixed intervals. Use a [slider](slider.md) instead.

### Anatomy

The radio button comprises two parts:

1. **Button**: Indicates whether the option is selected.
2. **Text**: Describes the purpose of the radio button. The text is optional if the purpose of the radio button is already indicated by other elements.

*Image: Anatomy of the radio button*

### Behavior and Interaction

The user can select a radio button by clicking on the button or the content. Note that clicking again on a checked option does not uncheck it. However, clicking on a different option transfers selection to that option. The user can select only one option from a group of radio buttons.

*Radio button – live example*

### Related Links

##### Components

- [Combo Box](combo-box-web-component.md)
- [Checkbox](checkbox-web-component.md)
- [List](list-web-component.md)
- [Select](select-web-component.md)
- [Slider](slider.md)
- [Switch](switch.md)

## Style

### Accessing the component in the SAP Web UI Kit

The SAP Web UI Kit represents the visual appearance of the component. Design characteristics such as color, metrics and general states can be directly inspected. All the variants of the component can be turned on and off when used in a design file via the property list on the right side of the canvas.

### Related Links

[Design Language Basics](../foundations/visual/look-feel-and-wording.md)

Check the Visual Foundations section for design language essentials.
