# Color Pickers - Overview

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../../../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

Color pickers are UI components used to select colors. They support both predefined color selection and custom color input.

In the SAP Design System for Web, color selection is supported by the following components:

- Color Palette
- Color Palette Popover
- Color Picker

Each component supports a different level of customization and interaction. Use this overview to choose the appropriate component for your use case.

## Variants

### Color Palette

A UI component for selecting predefined colors.

- **Use when:** Users need to select a color from a predefined palette.
- **Behavior:** Displays up to 15 predefined colors and supports color selection.
- **Example:** Color palette displaying 15 predefined colors.

*Image: Color palette showing 15 predefined color swatches arranged in 3 rows.*

Color palette

For complete guidance, see the [Color Palette](../../../ui-elements/color-palette.md).

### Color Palette Popover

A popover for selecting predefined colors or creating custom colors.

- **Use when:** Users need to both select colors from a predefined set, or create their own.
- **Behavior:** Supports selecting a default color, a predefined color, a custom color, or one of up to 5 recent colors.
- **Example:** Color palette popover showing a selected color and its appearance in recently used colors.

*Image: Color palette popover showing a selected color, a Default Color section, a More Colors link, and recently used color swatches.*

Color palette popover

For complete guidance, see the [Color Palette Popover](../../../ui-elements/color-palette-popover.md).

### Color Picker

A UI component for creating custom colors.

- **Use when:** Users need to define their own colors.
- **Behavior:** Supports full color customization with RGBA and HSLA input modes, including transparency.
- **Example:** Color picker popover with selected blue hue through the color picker circle, hue and transparency sliders, hex code, and RGBA inputs.

*Image: Color picker showing a selected blue color, hue and transparency sliders, a hex color value field, and RGBA input fields.*

Color picker

For complete guidance, see the [Color Picker](../../../ui-elements/color-picker.md).

## Component Usage Guidance

| Component | Use when... | Behavior | Example |
|---|---|---|---|
| **Color Palette** | Selecting colors. | Displays a set of predefined colors. | Selecting the color light sea green. |
| **Color Palette Popover** | Selecting a default color, predefined color, or custom color. | Supports selecting a default or predefined color, creating a new one, or selecting from recent colors. | Selecting light sea green from recently used colors. |
| **Color Picker** | Creating custom colors. | Supports full color customization with RGB(A) and HSL(A) inputs and transparency. | Selecting a blue hue and adding transparency to it. |

For detailed design guidelines, see the individual pages for each component variant.

## Related Links

#### Guidelines

**Components**\
[Color Palette](../../../ui-elements/color-palette.md)\
[Color Palette Popover](../../../ui-elements/color-palette-popover.md)\
[Color Picker](../../../ui-elements/color-picker.md)
