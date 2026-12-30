# Color Palette Popover

The color palette popover encapsulates the color palette and the color picker within a popover.

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

The color palette popover is a UI component that contains the [color palette](color-palette.md) and the [color picker](color-picker.md) within a [popover](popover.md). Use it to provide color selection in [toolbars](toolbar-overview.md) (for example, triggered by a [button](button.md)). The popover supports selecting from up to 15 predefined colors or defining a custom color if needed.

The color palette popover is also used inside the [rich text editor](rich-text-editor.md) for changing text and background colors.

Color palette popover

### Component availability

The color palette popover component is available in the following libraries:

| Library | Technical Name | Identifier |
|---|---|---|
| SAPUI5 Demo Kit | sap.m.ColorPalette | :badge, info, large, _, SAPUI5: |
| SAP Web Components | ui5-color-palette-popover | :badge, info, large, _, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Color Palette Popover | :badge, info, large, _, Figma: |

The guideline covers the color palette popover component. For other color picker types, see the [Color Pickers Overview](../foundations/best-practices/ui-elements/color-pickers-overview.md).

## When to Use

**Do**

Use the color palette popover to:

- Let users select a color from a predefined palette and define their own colors.
- Enable color selection as part of a toolbar action. Use a [button](button.md) or [menu button](menu-button.md) to trigger the color palette popover.

**Don't**

Don’t use the color palette popover to:

- Enable users to select colors directly on the page (for example, inside a [form](form.md)). Use the [color palette](color-palette.md) or the [color picker](color-picker.md) instead.
- Address scenarios where users rarely use colors from a predefined palette and almost always define custom colors instead. In this case, use the [color picker popover](color-picker-popover.md).

**Top tip:**

- Use a [button](button.md), [link,](link.md) or a value help icon from an [input field](input-field.md) to trigger the color palette popover.
- Display the selected color in another location (for example, as a color value inside the triggering [input field](input-field.md)).
- Selecting the default color applies the predefined application color. Default color availability and behavior are application-specific and optional.
- The color picker displays the last 5 selected colors to support quick reselection.
- Adding more than five colors overrides existing ones from left to right.
- The color picker dialog uses white as a default color if no color is selected.
- Display tooltips with the swatch name on hover.
- Place the color palette popover in a responsive container to support different screen sizes.

## Anatomy

1. **Color palette container:** Contains all elements within the popover.
2. ***Default Color*** **button (optional):** Supports selecting or reverting to a predefined default color. Use one of the predefined colors in the swatch container as the default color.
3. **Swatch container:** A set of predefined colors for easy selection. Supports defining between 2 and 15 colors.
4. **Swatch:** Single color, part of the palette.
5. **Recent colors (optional):** Displays the last 5 selected colors.
6. ***More Colors...*** **button (optional):** A [link](link.md) that opens a [color picker](color-picker.md) in a [dialog](dialog.md).

Color palette popover anatomy

## Types

The color palette popover has five different types based on which anatomy elements are included:

**А.** Color palette popover with all anatomy elements**\
B.** Color palette popover with *Default Color* button and recent colors section**\
C.** Color palette popover with *More Colors...* button and recent colors section**\
D.** Color palette popover with recent colors section**\
E.** Color palette with color swatches for the predefined colors

Color palette popover types

## States

### Component states

The color palette popover has only one component state: enabled.

**Enabled state:** The swatches are interactive and can be used for color selection.

Enabled component state

For more information, see [Component states](../foundations/interaction/states/interaction-foundations-component-states.md).

### Interaction states

The swatches have two interaction states: regular and hover.

**A. Regular:** The default state of the swatch.\
**B. Hover:** Displays the hover state when the cursor is over an enabled swatch.

Regular and hover swatch states

The buttons have three interaction states: regular, hover, and down.

**A. Regular:** The default state of the button.\
**B. Hover:** A state when the cursor of a pointing device is placed over an enabled button.

Regular and hover button states

**C. Down:** Displays the pressed state while the button is pressed.

Down button state

For more information, see [Interaction States](../foundations/interaction/states/interaction-foundations-interaction-states.md).

### Selection states

The color palette popover has two selection states: unselected and selected.

**A. Unselected:** Displays the default state.\
**B. Selected:** Indicates the selected element with a gray border.

Selection states

For more information, see [Selection States](../foundations/interaction/states/interaction-foundations-selection-states.md).

### Focus state

The focus state indicates which element is currently active. Keyboard and assistive technology users rely on the focus state to follow the interaction.

**Focus:** Appears as an additional blue border around the swatch.

Focus state

For more information, see [Focus States](../foundations/interaction/states/interaction-foundations-focus-states.md).

## Behavior and Interaction

### Mouse interaction

#### Opening a color palette popover

The color palette popover supports triggering from elements such as a [button](button.md) or a [link](link.md). The example below demonstrates a button as the triggering element.

**A:** The color palette popover is closed by default.\
**B:** Hovering over a button or link shows the hover state.\
**C:** Left-clicking the button applies down and focus states.\
**D:** Releasing the button or link opens the color palette popover and moves focus to the *Default Color* button.

Opening a color palette popover

#### Selecting a default color

Selecting the default color applies the application's predefined color. The availability, behavior, and configuration of this default are application-specific and may not always be set.

**A:** When the user left-clicks the *Default Color* button, it receives a down state and keeps its focus.\
**B:** After the user releases the click, the color palette popover closes, and the selected color applies.

Selecting the “Default Color” button

**C:** When the cursor is over the link or button, it receives hover state.\
**D:** When the user reopens the color palette popover, the lately used default color goes in the list with recently used colors.

The selected default color appears in recent colors section upon reopening the color palette popover

#### Selecting a color from the predefined color palette

**A:** When the user moves the cursor over a color swatch, it receives a hover state.\
**B:** When the user left-clicks the color swatch, it receives selected and focus states. After releasing the click, the color palette popover closes and the selected color applies.

Selecting a color swatch from the predefined color palette

After reopening the color palette popover, focus will return to the swatch that was last selected. Additionally, this color will be added to the recently used colors list.

#### Selecting a recent color

If colors have been selected previously, they appear below the main palette for reuse.

**A:** Clicking a swatch from the recently used colors list displays the selected state on that swatch and moves focus to it.\
**B:** Releasing the click closes the color palette popover and applies the selected color.

Selecting a recent color from the color palette popover

If the user hasn't selected any colors, the recent colors section remains empty and cannot be interacted with.

#### Adding more colors

To add a color different from the predefined set, the user can use the *More Colors...* button which opens a color picker dialog. The additional colors will appear in the list with recent colors at the bottom of the color palette popover. The available color slots are limited to five and if the user adds more than five colors, the new colors override the existing ones from left to right.

**A:** When the user left-clicks the *More Colors...* button, it receives a down and focus states. The previously selected swatch remains in selected state but looses its focus.\
**B:** After choosing the *More Colors...* button, the color picker dialog opens.

- **If no color is selected:** White is used as a default color.
- **If a recent color is already selected:** The dialog loads that color's settings.

In both cases, all sliders and input fields display the corresponding values, and focus is automatically set to the hue slider handle.

Opening the color picker dialog

**C:** Moving the color picker circle updates the hue slider, hex code, color preview, and HSL(A) or RGB(A) values.\
**D:** Clicking the *OK* button shows the pressed and focus states. Releasing the click closes the color picker dialog and applies the new color.

Changing color via the color picker

**E:** Reopening the color palette popover sets initial focus to the previously selected swatch. The recent colors list updates with the latest selection, replacing the oldest color from left to right.

Reopening the color palette sets initial focus to the previously selected swatch

### Touch interaction

On touch devices, the behavior is similar to the mouse interaction, without the hover state.

For more information, see [Gestures](../foundations/interaction/gestures.md).

### Tooltips

Display tooltips with the corresponding swatch name when users hover over swatches.

Color swatch tooltip

For more information, see [Using Tooltips](../foundations/best-practices/ui-elements/using-tooltips.md).

**Guideline:**

Predefined swatch colors are not themeable, but use their web-standard color names for tool-tipping. For custom colors, use one of the 140 standard web CSS colors. For non-standard colors, use hexadecimal color codes.

For more information, see [Colors](../foundations/visual/colors-overview.md).

## Responsiveness

The color palette popover supports cozy and compact content densities.

Compact (A) and cozy (B) content densities

The color palette popover is not responsive. Place it in a responsive container so it adapts to screen size.

For more information, see [Content Density](../foundations/visual/cozy-compact.md).

On mobile devices, the color palette popover expands to a full-screen [dialog](dialog.md).

Color palette popover on mobile screen

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.

For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following keyboard combinations are supported by the color palette popover component.

| Key Combination | What it Does |
|---|---|
| **Tab** | Focus is on a swatch item, confirms the selection and closes the popup.<br>Focus is on *Default Color*, confirms the default color and closes the popup.<br>Focus is on *More Colors...*, closes the popup, *More colors* is not triggered, this action requires a dedicated **Enter** or **Space**. The previous color value is still valid, as a new color was not explicitly confirmed by the user via **Enter** or **Space**. |
| **Shift \+ Tab** | Same as **Tab** \- confirms, and navigates the focus back to the UI element which triggered the color palette popover. |
| **Space** or **Enter** | Selects a color palette swatch item, confirms and closes the color palette popover. If focus is on the item *More Colors...* it triggers the link. |
| **Esc** | Cancels the task to select a color palette item, closes the popup and returns focus to the UI element which triggered the color palette popover. |
| **Left Arrow**<br>**Up Arrow**<br>**Right Arrow**<br>**Down Arrow** | Arrow keys navigate focus into the according direction of the key. The buttons *Default Color* and *More colors...* are handled as color palette items, these are also part of the arrow key navigation. |
| **Home** | Moves focus to the first item of the current row.<br>If the focus is already on the first item of the current row, move the focus onto the very first swatch of the popup, typically the *Default Color* item. |
| **End** | Moves focus to the last item of the current row.<br>If the focus is already on the last item, and the key is pressed again, move focus onto the last swatch item in the popup, typically the *More Colors* item. |

### Screen reader support

For additional details on screen reader support and Accessible Rich Internet Applications (ARIA), see UI5 Screen Reader Support and WAI-ARIA Authoring.

## Framework Comparison

There are no differences between SAPUI5 and SAP Web Components regarding the component’s behaviors and framework-specific patterns.

## Related Links

#### Guidelines

**Components**\
[Color Palette](color-palette.md)\
[Color Picker](color-picker.md)\
[Rich Text Editor](rich-text-editor.md)
