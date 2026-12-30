# Text

You can use the text component to display a given text.

## Usage

**Info:**

This guideline describes the **target design** for the text. Some features are not yet implemented in the text web component.

### Intro

You can use the text component to display a given text.

### When to Use

Do

Use the text component if you want to display text inside a form, table, or other content area.

Don't

Don’t use the text component if you want to label another component (such as an input field). Use the [label](label-web-component.md) instead.

### Behavior and Interaction

#### Wrapping and Truncation

A text can wrap, truncate, or combine wrapping and truncation. In the combined variant, you define a maximum number of lines. The text wraps until the last line is reached and truncates at the end of the last line.

*Image: Text wraps*

*Image: Text truncates*

*Image: Combined wrapping and truncation with 2 lines*

#### Wrapping with Hyphenation

Text can wrap with or without hyphenation. If you activate hyphenation, words that no longer fit into the current line are split in to syllables. Syllables that don’t fit into the current line are wrapped to the next line. The breakpoint is marked with a hyphen.

*Image: Text wraps with hyphenation*

#### Preserve White Space

Some text formats can include spaces (such as ID formats with spaces and tabs). To ensure that these texts are displayed accurately, you can configure the text component to preserve white space within the text.

*Image: Text with and without preserved white space*

#### Empty Indicator Mode

You can display an n-dash (“–”) to denote an empty text. This can make information easier for users to scan, such as empty values in forms.

Depending on the user’s language, the symbol may vary.

*Image: Empty text indicator in a form*

### Related Links

##### Components

- [Label](label-web-component.md)
- [Wrapping and Truncation](../foundations/interaction/wrapping-and-truncation.md)

## Style

### Accessing the component in the SAP Web UI Kit

The SAP Web UI Kit represents the visual appearance of the component. Design characteristics such as color, metrics and general states can be directly inspected. All the variants of the component can be turned on and off when used in a design file via the property list on the right side of the canvas.

### Related Links

[Design Language Basics](../foundations/visual/look-feel-and-wording.md)

Check the Visual Foundations section for design language essentials.
