# Color Picker

The color picker is a UI component used to select colors using different input methods.

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

The color picker is a UI component used to select colors using different input methods.

*Image: Color picker with a rectangular gradient ranging from black through shades of blue to white, a horizontal color spectrum beneath it, and Hex and RGBA input fields.*

Color picker

### Component availability

The color picker component is available in the following libraries:

| Library | Technical Name | Identifier |
|---|---|---|
| SAPUI5 Demo Kit | sap.ui.unified.ColorPicker | :badge, info, large, _, SAPUI5: |
| SAP Web Components | ui5-color-picker | :badge, info, large, _, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Color Picker | :badge, info, large, _, Figma: |

The guideline covers the color picker component. For other color picker types, see the [Color Pickers Overview](../foundations/best-practices/ui-elements/color-pickers-overview.md).

## When to Use

**Do**

Use the color picker to:

- Select any color freely.

**Don't**

Don’t use the color picker to:

- Select a color from a predefined set. Use the [color palette](color-palette.md) instead.
- Select a color from a predefined set, with an option to define custom colors. Use the [color palette popover](color-palette-popover.md) instead.

**Top tip:**

- Use the default color picker to offer full color customization, including RGBA and HSLA inputs and alpha channel for transparency.
- Use the simplified color picker to provide a focused color selection experience.
- The component adjusts values that exceed or fall below allowed HSLA or RGBA ranges.
- Provide a tooltip for each swatch item in the color picker.
- Place the color picker in a responsive container to support different screen sizes.

## Anatomy

The color picker consists of the following elements:

1. **Color picker container:** Sets lightness and saturation.
2. **Color picker circle:** Selects a color.
3. **Hue slider:** Adjusts the hue.
4. **Transparency slider:** Adjusts the transparency (“alpha channel”).
5. **Hex input:** Sets the color using a hexadecimal value.
6. **Color mode switching button:** Switches between RGBA and HSLA mode.
7. **Color mode panel:** Displays HSLA, RGBA, or both input sets.
8. **Comparison color fields:** Display the current and selected colors .

*Image: Color picker with eight numbered callouts pointing to elements of the color gradient, color spectrum, and HEX and RGBA input fields.*

Color picker anatomy

## Types

### Default color picker

The default color picker supports full color customization, including transparency through the alpha channel. It provides two sets of input controls:

**A:** Red / Green / Blue / Alpha (RGBA)\
**B:** Hue / Saturation / Lightness / Alpha (HSLA)

Users can toggle between RGBA and HSLA input modes based on task requirements. Use this type for advanced scenarios that require precise color and transparency control.

*Image: Two color pickers labeled A and B: (A) input fields labeled R, G, B, and A, and (B) input fields labeled H, S, L, and A.*

Default color picker

### Simplified color picker

The simplified color picker supports hue, saturation, and lightness, without an alpha channel.

Displays the current and selected colors for comparison. Supports text input for hex values only. Use this component for scenarios that require a focused color selection experience without RGBA or advanced input options.

*Image: Color picker with a rectangular color gradient at the top, a horizontal color spectrum beneath it, a color preview swatch in the bottom-left corner, and a Hex input field on the right.*

Simplified color picker

## States

### Component states

The color picker has only one component state: enabled.

**Enabled:** Displays the interactive state for color selection.

*Image: Color picker displaying a blue color gradient at the top, a horizontal color spectrum beneath it, a color preview swatch in the bottom-left corner, and Hex and RGBA input fields on the right.*

Component state

For more information, see [Component States](../foundations/interaction/states/interaction-foundations-component-states.md).

### Interaction states

#### Slider interaction states

The slider has two interaction states: regular and hover.

**A. Regular:** Displays the default state of the slider.\
**B. Hover:** Displays the hover state when the cursor is over the slider.

*Image: Color picker with callout A pointing to the color gradient at the top and callout B pointing to the horizontal color spectrum beneath it.*

Slider interaction states

#### Color mode switching button interaction states

The color mode switching button has three interaction states: regular, hover, and down.

**A. Regular:** Displays the default state.\
**B. Hover:** Displays the hover state when the cursor is over an enabled button.\
**C. Down:** Displays the down state while the button is being pressed.

*Image: Three color pickers labeled A, B, and C, each displaying a blue color gradient, a horizontal color spectrum, and RGBA input fields. Callouts A, B, and C point to the up and down arrow controls beside the alpha input field: (A) without a border, (B) with a gray background and border, and (C) with a white background and blue border.*

"Color mode switching button” interaction states

For more information, see [Interaction States](../foundations/interaction/states/interaction-foundations-interaction-states.md).

### Focus states

The focus state indicates which element is active, helping keyboard and assistive technology users follow the interaction.

**Focus** appears as an additional border around the slider handle.

*Image: Color picker displaying a blue color gradient at the top, a horizontal color spectrum beneath it, a transparency slider with its handle outlined by a pink circle, a color preview swatch in the bottom-left corner, and Hex and RGBA input fields on the right.*

Focus state

For more information, see [Focus States](../foundations/interaction/states/interaction-foundations-focus-states.md).

## Behavior and Interaction

### Mouse interaction

#### Picking a color in the color picker box

**A:** If no color is selected, white is used as the default color. The hex always contains a value and cannot remain empty.\
**B:** To select a different color, the user drags the color picker circle to the desired position.\
**C:** When the user drags the color picker circle, the hex code, RGBA values, and comparison color fields update in real time to reflect the current color selection.

*Image: Three color pickers labeled A, B, and C: (A) a blue color gradient with Hex value #ffffff and a cursor to its right, (B) the same gradient with the cursor pointing to its bottom-right corner, and (C) a light blue gradient with Hex value #bed8ed and the cursor pointing to its upper-right area.*

Picking a color with the color picker circle

#### Setting a different transparency

**A:** The transparency slider is set to 100%. The user can drag the slider horizontally to decrease transparency.\
**B:** Decreasing transparency updates the alpha value (for example, to 0.5) and the comparison color fields.

*Image: Two color pickers labeled A and B: (A) a light blue color with alpha value 1, and (B) the same color with alpha value 0.5.*

Changing the transparency

#### Setting a different hue

**A:** The hue slider starts at red. The user can drag the slider horizontally to adjust the hue.\
**B:** The hex code, RGBA values, and comparison color fields update accordingly.

*Image: Two color pickers labeled A and B: (A) a pink-toned gradient with Hex value #eac3c0, and (B) a blue-toned gradient with Hex value #bed8ed.*

Changing the hue

#### Changing the color mode panel

**A:** The current color mode is set to RGBA.\
**B:** Hovering over the color mode switching button displays the hover state.

*Image: Two color pickers labeled A and B, both displaying Hex value #38b7fa and RGBA values 201, 95, 60, and 0.3, with (B) showing a cursor over the up and down arrow controls beside the alpha input field.*

Moving the cursor over the color mode switching button

**C:** Clicking the color mode switching button applies down and focus states and initiates the switch to HSLA.\
**D:** Releasing the pointer keeps the down state and and completes the mode switch from RGBA to HSLA.

*Image: Two color pickers labeled C and D: (C) input fields labeled R, G, B, and A, with a cursor pointing to the up and down arrow controls beside the alpha input field and a mouse icon; (D) input fields labeled H, S, L, and A.*

Changing the color mode from RGBA to HSLA

#### Interacting with the RGBA inputs maximum valid value

Users can also select colors by entering values directly into the HSLA, RGBA, or hex inputs. Entering a value above the allowed range automatically adjusts it to the maximum valid value.

**A:** Displays the open color picker with current RGBA and hex values.\
**B:** When hovered over, the green (G) input field receives a hover state.

*Image: Two color pickers labeled A and B, both displaying a light blue gradient with Hex value #bed8ed and RGBA values 190, 216, 237, and 1\. In B, the cursor is positioned over the G input field, which is outlined with a blue border, with a mouse icon below it.*

Hovering over the green (G) input field

**C:** Double-tapping the green (G) input field applies the active state for quick editing.\
**D:** Entering a value of 300 exceeds the maximum value of 255\.\
**E:** Upon confirming the entry, the system automatically corrects the value to 255 and updates the hex code, RGBA values, and comparison color fields.

*Image: Three color pickers labeled C, D, and E: (C) RGBA values 190, 216, 237, and 1, (D) the green value changed to 300, and (E) the green value displayed as 255\.*

Changing the value of the green (G) input field

#### Interacting with the RGBA inputs minimum valid value

When entering a value less than 0 in the HSLA or RGBA input fields, the component automatically adjusts the value to 0\.

#### Interacting with the HSLA inputs maximum and minimum valid value

When entering a value greater than 360 or lower than 0 (the allowed HSLA inputs value), the component automatically adjusts the value to the allowed one.

### Touch interaction

On touch devices, the behavior matches mouse interaction without the hover state. Users can interact via one finger tap and drag gestures.

For more information, see [Gestures](../foundations/interaction/gestures.md).

### Tooltip

Provide a tooltip for each swatch item.

*Image: Color picker with hand cursors positioned above tooltips labeled Hue, Alpha, Hex, New Color, Current Color, and Change Color Mode.*

Color picker tooltips

For more information, see [Using Tooltips](../foundations/best-practices/ui-elements/using-tooltips.md).

## Responsiveness

The color picker supports cozy and compact content densities.

*Image: Two color pickers labeled A and B: (A) a compact layout with a color gradient, spectrum, and input fields, and (B) a wider layout with the same elements.*

Compact (A) and cozy (B) content densities

The color picker does not adapt responsively. Place it in a responsive container to support different screen sizes.

For more information, see [Content Density](../foundations/visual/cozy-compact.md).

On mobile devices, the color picker appears as a full-screen [dialog](dialog.md).

*Image: Color Picker dialog with a blue color gradient at the top, a horizontal color spectrum and transparency slider beneath it, a vertical color preview swatch on the right, four numeric input fields showing 201, 95%, 60%, and 0.33, and OK and Cancel buttons at the bottom.*

Color picker on mobile screen

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.

For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following keyboard combinations are supported by the color picker component.

| Key Combination | What it Does |
|---|---|
| **Tab** | Moves focus to the next focusable UI element. |
| **Shift \+ Tab** | Backwards navigation. |
| **Right Arrow** or<br>**Up Arrow** | If focus is on the slider, increases slider value by one step. |
| **Left Arrow or**<br>**Down Arrow** | If focus is on the slider, decreases slider value by one step. |
| **Space** | If the focus is on the *Color Mode Switching* button by pressing *Enter* the mode changes. |
| **Enter** | On key down: same as "Space". |
| **Home** | If the focus is on the handle of a horizontal slider, pressing *Home* sets slider to its minimum value. |
| **End** | If the focus is on the handle of a horizontal slider, pressing *End* sets slider to its maximum value. |
| **Page Up** | If the focus is on the handle of a horizontal slider, pressing *Page Up* increases slider value multiple steps. In this slider, jumps 36 steps. |
| **Page Down** | If the focus is on the handle of a horizontal slider, pressing *Page Down* decreases slider value multiple steps. In this slider, jumps 36 steps. |

### Screen reader support

For additional details on screen reader support and Accessible Rich Internet Applications (ARIA), see UI5 Screen Reader Support and WAI-ARIA Authoring.

## Framework Comparison

There are no differences between SAPUI5 and SAP Web Components regarding thе component's behaviors and framework-specific patterns.

## Related Links

#### Guidelines

**Components**\
[Color Palette](color-palette.md)\
[Color Palette Popover](color-palette-popover.md)
