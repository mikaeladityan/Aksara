# Color Palette

Use the color palette to let users choose a color from a predefined set of colors.

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

The color palette is a UI component used to select a color from a predefined set. The colors are fixed and do not change with the theme.

*Image: Color palette with five columns and three rows of differently colored swatches.*

Color palette

### Component availability

The color palette component is available in the following libraries:

| Library | Technical Name | Identifier |
|---|---|---|
| SAPUI5 Demo Kit | sap.m.ColorPalette | :badge, info, large, _, SAPUI5: |
| SAP Web Components | ui5-color-palette | :badge, info, large, _, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Color Palette | :badge, info, large, _, Figma: |

The guideline covers the color palette component. For other color picker types, see the [Color Pickers Overview](../foundations/best-practices/ui-elements/color-pickers-overview.md).

## When to Use

**Do**

Use the color palette to:

- Select one color from a predefined set.
- Define a set of 2 to 15 predefined colors.
- Select from predefined colors only.

**Don't**

Don’t use the color palette to:

- Enable full color selection. Use the [color picker](color-picker.md) instead.
- Define custom colors. Use the [color palette popover](color-palette-popover.md) instead.

**Top tip:**

- Provide a tooltip for every swatch item.
- Place the color palette in a responsive container to support different screen sizes.

## Anatomy

The color palette consists of the following element:

1. **Swatch:** Single color, part of the palette.

The color palette supports defining colors from a predefined set.

*Image: Color palette with callout 1 pointing to the yellow swatch in the top-left corner.*

Color palette anatomy

## Types

The color palette displays a predefined set of 2 to 15 colors in a container.

*Image: Color palette with three rows of swatches: two rows of colors, including yellow, coral, green, pink, and purple, and a bottom row of grayscale swatches ranging from white to black.*

Color palette type

## States

### Component states

The color palette is available in enabled state only.

**Enabled:** Displays the color swatches in an interactive state.

*Image: Color palette with five columns of color swatches arranged in three rows.*

Component state

For more information, see [Component states](../foundations/interaction/states/interaction-foundations-component-states.md).

### Interaction states

The color palette has two interaction states: regular and hover.

**A: Regular:** Displays the default state.\
**B: Hover:** Displays the hover state when the cursor is over an enabled swatch.

*Image: Color palette with callout A pointing to a yellow swatch in the top-left corner and callout B pointing to a purple swatch in the top-right corner.*

Interaction states

For more information, see [Interaction States](../foundations/interaction/states/interaction-foundations-interaction-states.md).

### Selection states

The color palette swatches have two selection states: unselected and selected.

**A: Unselected:** Displays the default state.\
**B: Selected:** Indicates the selected swatch.

*Image: Color palette with callout A pointing to a yellow swatch in the top-left corner and callout B pointing to a purple swatch in the top-right corner, outlined with a purple border.*

Selection states

For more information, see [Selection States](../foundations/interaction/states/interaction-foundations-selection-states.md).

### Focus states

The focus state indicates which element is focused. Keyboard and assistive technology users rely on the focus state to follow the interaction.

**Focus:** Appears as an additional border around the swatch.

*Image: Color palette with three rows of differently colored swatches and a purple swatch in the top-right corner outlined with a purple border.*

Focus state

For more information, see [Focus States](../foundations/interaction/states/interaction-foundations-focus-states.md).

## Behavior and Interaction

### Mouse interaction

#### Selecting a color

**A:** Displays the regular state when not hovered.\
**B:** Hovering the swatch displays the hover state.\
**C:** Clicking the swatch applies focus.\
**D:** Releasing the pointer selects the swatch and keeps focus.

*Image: Four steps labeled A, B, C, and D: (A) a mouse pointer next to a green swatch, (B) the pointer over the swatch, (C) the pointer over the swatch with the mouse button highlighted, and (D) the swatch outlined with a blue border.*

Selecting a color from a color palette

#### Selecting a new color while there is already a selected one

**A:** No interaction: Keeps the current selection.\
**B:** Hovering a new swatch displays the hover state while the previous swatch remains selected and focused.\
**C:** Pressing a new swatch applies focus while the previous swatch remains selected.\
**D:** Releasing selects the new swatch and removes selection from the previous one.

*Image: Four color palettes with two rows of swatches, labeled A, B, C, and D: (A) a green swatch outlined with a blue border and a mouse pointer next to it, (B) the pointer over a coral swatch, (C) the pointer over the coral swatch with the mouse button highlighted, and (D) the coral swatch outlined with a blue border.*

Selecting another color from a color palette

### Touch interaction

On touch devices, the behavior matches mouse interaction, without the hover state.

For more information, see [Gestures](../foundations/interaction/gestures.md).

### Tooltip

Hovering a swatch displays a tooltip with the color name.

*Image: Color palette with a tooltip displaying "Color 8: Olive Drab" when hovering over a green swatch.*

Color swatch tooltip

For more information, see [Using Tooltips](../foundations/best-practices/ui-elements/using-tooltips.md).

## Responsiveness

The color palette supports cozy and compact content densities.

*Image: Two color palettes labeled A and B: A shows a compact arrangement of color swatches, while B shows a larger arrangement with wider swatches.*

Compact (A) and cozy (B) content densities

The color palette does not adapt responsively. Place it in a responsive container to support different screen sizes.

For more information, see [Content Density](../foundations/visual/cozy-compact.md).

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.\
For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following key combinations are supported by the SAPUI5 color palette component.

| Key Combination | What it Does |
|---|---|
| **Tab** | Moves focus into the color palette and sets focus position to the first swatch item of the group.<br>Moves focus out of the color palette UI element and moves to the next UI element of the tab order. |
| **Shift \+ Tab** | Backwards navigation. |
| **Left Arrow**<br>**Up Arrow**<br>**Right Arrow**<br>**Down Arrow** | Navigate between items. |
| **Space** or **Enter/Return** | Select the focused color swatch. |

### Screen reader support

For additional details on screen reader support and Accessible Rich Internet Applications (ARIA), see UI5 Screen Reader Support and WAI-ARIA Authoring.

## Framework Comparison

There are no differences between SAPUI5 and SAP Web Components regarding thе component's behaviors and framework-specific patterns.

## Related Links

#### Guidelines

**Components**\
[Color Palette Popover](color-palette-popover.md)\
[Color Picker](color-picker.md)
