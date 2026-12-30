# Link

A link (also known as a hyperlink) is an interactive text element. It is typically used for navigation, allowing users to move between different pages or sections of an application.

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

A link (also known as a hyperlink) is an interactive text element. It is typically used for navigation, allowing users to move between different pages or sections of an application.

*Image: Link example showing the text “Terms of Use” displayed as a clickable hyperlink.*

Link

### Component availability

This component is available in the following libraries:

| Library | Technical Name | Identifier |
|---|---|---|
| SAPUI5 Demo Kit | sap.m.Link | :badge, info, large, _, SAPUI5: |
| SAP Web Components | ui5-link | :badge, info, large, _, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Link | :badge, info, large, _, Figma: |

## When to Use

**Do**

Use the link to:

- Navigate to another page.
- Jump to an anchor.
- Open an external URL.

**Don't**

Don't use the link to:

- Тrigger actions (like submitting a form). Use a [button](button.md) instead.
- Represent the object itself. In this case, use an [object identifier](object-display-elements.md#object-identifier) that displays the object's details in a [quick view](quickview.md) or a [popover](popover.md).
- Serve decorative purposes when there is no target or reference to link to.

**Top tip:**

- Use meaningful link text that describes the outcome (for example, *View Sales Order*). Avoid generic text such as *Click here* or *Link*.
- Avoid using two icons simultaneously in a link.

## Anatomy

A link is interactive text, indicated by color and underline.

1. **Text link:** Provides context about what the link refers to.
2. **Underline:** Helps recognize the link by applying an underline based on the link style and the corresponding interaction state.
3. **Icon (optional):** Displays a symbol to help clarify what the link does.

*Image: Anatomy of link with numbered pointers for link text, underline and icon link.*

Anatomy of a link

## Types

### Link types

**A. Default link:** A standard link style. Use it for regular navigation.

**B. Emphasized link:** A link style with increased visual emphasis. Use it when a link needs stronger visual prominence than default links.

**C. Subtle link:** A link style with reduced visual emphasis. Use it only in tables to distinguish secondary links in dense data lists. Do not use subtle links outside tables.

*Image: Link types: default – regular (A), emphasized – bolded (B), subtle – underlined (C).*

Link types

### Link with icon

Use a link with an icon when the icon helps clarify the link’s purpose and destination, such as a file type (PDF, spreadsheet) or an object type (user, order, attachment).

*Image: Two links showing text "Terms of Use" with a chain icon before the text and another one after the text.*

Link with icons on the leading and trailing sides

## States

### Component states

The link component has two states: enabled and disabled.

**A. Enabled state:** The link is interactive.\
**B. Disabled state:** The link is not interactive.

*Image: Link component shown in two states: enabled (A) and disabled (B).*

Link component states: enabled (A) and disabled (B)

For more information, see [Component States](../foundations/interaction/states/interaction-foundations-component-states.md).

### Interaction states

The link component has four interaction states: regular, hover, visited, and down.

**A. Regular state:** Displays the default interaction state of the component.\
**B. Hover state:** Displays the hover state when the cursor is over an enabled link.\
**C. Visited state:** Displays the visited state after the link has been clicked.\
**D. Down state:** Displays the pressed state while the link is pressed.

*Image: Link in four different interaction states: regular (A), hover (B), visited (C), and down (D).*

Link interaction states: regular (A), hover (B), visited (C), and down (D)

For more information, see [Interaction States](../foundations/interaction/states/interaction-foundations-interaction-states.md).

### Focus states

The focus state indicates which component is currently focused and ready for keyboard interaction.

**A. Unfocused state:** Displays the unfocused state with no extra highlight.\
**B. Focused state:** Displays the focused state with a visible highlight.

*Image: Link in two focus states: unfocused (A) and focused – – highlighted (B).*

Link focus states: unfocused (A) and focused (B)

For more information, see [Focus States](../foundations/interaction/states/interaction-foundations-focus-states.md).

### Empty state :badge, info, large, \_, SAPUI5 only:

The empty state indicator uses an en dash (–) line. It is displayed when the link component has no text.

*Image: Link in regular state (A) and empty state – only showing an en dash line (B).*

Regular link (A) and empty state of a link (B)

## Behavior and Interaction

### Mouse interaction

The link appears in its default style when presented (A). When the cursor moves over it, the link provides visual feedback, typically by adding an underline, to indicate that it is interactive (B). When the user clicks the link, it momentarily displays a pressed state to confirm the interaction (C). After the click, the link retains a visible focus indicator (D). This helps maintain orientation, supports keyboard accessibility, and aligns with standard interaction patterns across the system.

*Image: Four-step sequence showing mouse interaction with link: regular (A), hover – underlined (B), pressed – highlighted (C) and focused – highlighted after release (D).*

Mouse interaction

### Canceling link activation

You can cancel the activation of the link before releasing the mouse button during the activation process.

The link appears in its default style when presented (A). As the cursor moves over it, the link offers immediate visual feedback, typically by adding an underline, to indicate that it is interactive (B). If the user presses the mouse button while over the link but then drags the pointer outside the link’s active area before releasing, the link’s activation is canceled (C). In this scenario, the link does not navigate or trigger any action. However, after the mouse button is released, even outside the link boundaries, the link retains a visible focus indicator to reflect the recent interaction (D).

*Image: Four-step sequence showing canceling link activation: regular (A), hover – underlined (B), down (C), focus after release (D).*

Canceling link activation

### Activating a link via context menu

The link appears in its default style when presented (A). As the user moves the cursor over it, the link provides visual feedback to indicate that it is interactive (B). When the user right-clicks the link, it briefly acknowledges the interaction before the context menu opens near the pointer (C). As the user moves through the menu, each item highlights to signal that it is selectable (D). Selecting a menu item triggers the corresponding action, for example, opening the link in a new tab or performing another browser-supported operation. This interaction follows standard platform conventions and does not interrupt the primary workflow.

*Image: Four-step sequence showing link with context menu: regular (A), hover (B), right-click (C), context menu open with hover on item (D).*

Triggering a link via context menu

### Touch interaction

Tapping the link initiates the interaction. Since hover states are unavailable on touch devices, a single-finger tap gesture is used to initiate the link interaction.

For more information, see [Tap (press and release).](../foundations/interaction/gestures.md#tap-press-and-release)

### Tooltips

Provide a tooltip when the link text is truncated, for text-only links and links with icons.

*Image: Link with truncated text and tooltip showing full text.*

Link with truncated text and a tooltip

For more information, see [Using Tooltips](../foundations/best-practices/ui-elements/using-tooltips.md).

## Responsiveness

The link does not change size according to the cozy or compact mode.

*Image: Link examples showing three variants—a standard text link, a text link with a trailing link icon, and a text link with a leading link icon.*

Link in compact and cozy mode

For more information, see [Content Density](../foundations/visual/cozy-compact.md).

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.

For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following keyboard combinations are supported by the SAPUI5 Link component.

| Key Combination | What It Does |
|---|---|
| **Tab** | Moves focus to the link. If focus is already there, moves focus to the next UI element. |
| **Shift \+ Tab** | Backward navigation. |
| **Enter/ Return** or **Spacebar** | Opens the link. |
| **Shift** | If **Spacebar** is pressed, releases the Link without opening it. |

### Screen reader support

For additional details on screen reader support and Accessible Rich Internet Applications (ARIA), see the UI5 Screen Reader Support and WAI-ARIA Authoring.

## Content

### Localization

The link component supports both left-to-right (LTR) and right-to-left (RTL) reading directions.

*Image: One text link and two icon links displayed in left-to-right (LTR) mode.*

Link in left-to-right mode

*Image: Two icon links and one text link displayed in right-to-left (RTL) mode.*

Link in right-to-left mode

### Wrapping and Truncation

The link component supports wrapping and truncation.

**A. Wrapping:** The link text automatically wraps to the next line when there isn’t enough horizontal space, so the full content remains visible on all screen sizes. This is the default behavior of the component.

**B. Truncation:** Avoid truncation. If you truncate the link text, provide the full text in a tooltip.

*Image: Link showing text behavior: (A) text wraps onto multiple lines to remain visible, and (B) long link text is truncated with an ellipsis.*

Wrapped (A) and truncated (B) link

For more information, see [Wrapping and Truncation](../foundations/interaction/wrapping-and-truncation.md).

## Features

### Opening a popover and a context menu

A link can be configured to open a popover when clicked, revealing additional content or options without navigating away from the current view. Alternatively, users can right-click the link to access a context menu, which provides additional actions based on standard browser behavior.

*Image: Link interaction examples: (A) clicking a “Popover link” opens a popover, and (B) right-clicking a “Context menu link” opens a context menu.*

Link opening a popover (A) or a context menu (B)

### Target options

The link supports different target options that define where the linked content opens.

The following target options are available: The link can open the linked document in a new browser window or tab (**blank**), in the parent frame if applicable (**parent**), in the same frame as the current page (**self**), or in the full browser window, replacing any existing frames (**top**).

*Image: Highlighted text link “Open SAP Homepage” is being clicked, opening the linked page in a new browser.*

Demonstrating interaction with target destination

## Framework Comparison

Some behaviors differ between frameworks due to implementation specifics. The table below summarizes the differences between SAPUI5 and SAP Web Components and lists the framework-specific patterns.

| Features | SAPUI5 | SAP Web Components |
|---|---|---|
| The link shows an empty state indicator using an en dash (–) line when no text content is provided. For more information, see Empty State. | Available | Not available |

## Related Links

#### Guidelines

**Components**\
[Button](button.md)\
[Object Display Components](object-display-elements.md)\
[Wrapping and Truncating Text](../foundations/interaction/wrapping-and-truncation.md)
