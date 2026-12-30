# Menu

A menu offers the user a list of alternative actions.

#### \<technical name of the component\>

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

The menu is a UI component used to display a list of actions. Actions can be grouped in submenus.

*Image: A standard menu showing different items – New File, New Folder (grayed out), Open, and Close.*

Menu

### Component availability

The menu component is available in the following libraries:

| Library | Technical Name | Identifier |
|---|---|---|
| SAPUI5 Demo Kit | sap.m.Menu | :badge, info, large, _, SAPUI5: |
| SAP Web Components | ui5-menu | :badge, info, large, _, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Menu | :badge, info, large, _, Figma: |

## When to Use

**Do**

Use the menu to:

- Display more than one action.
- Keep the user in the current context.
- Display only a small number of actions.

**Don't**

Don’t use the menu to:

- Provide only one option. Use a [button](button.md) instead.
- Provide a primary default action with additional secondary actions – use a [split button](button.md) instead.

**Top tip:**

- Use a limited number of menu items to maintain clarity and support quick scanning.
- Use single-level navigation or add submenus for nested levels. Keep nesting minimal to avoid complexity.
- Use single- or multiple-selection patterns based on the interaction requirement.
- When incorporating icons in menu list items, maintain consistent spacing across all to ensure proper alignment and improve readability.
- Use separators to group-related actions. Avoid excessive use to maintain scannability.
- Display tooltips for menu items when text is truncated or when additional clarification is required.

## Anatomy

### Menu

1. **Menu:** Container shown as an overlay.
2. **Menu Item:** List item that represents an action.
3. **Separator (optional):** Horizontal line that groups the menu items.

*Image: Menu anatomy with numbered pointers: 1\. Container, 2\. Menu item, 3\. Separator.*

Menu anatomy

### Menu Item

1. **Icon (optional):** Indicates the action triggered by the menu item.
2. **Text:** Describes the action that is triggered by the menu item. The text is mandatory.
3. **Additional text, icon, or both (optional):** Displayed at the end of the menu item to indicate a keyboard shortcut or a checkmark for selection.
4. **Navigation indicator:** Indicates that a submenu is available for the menu item.

The menu item adapts automatically based on the included elements.

*Image: Menu item anatomy showing icon (1), text (2), additional text (3), and navigation indicator (4).*

Menu item anatomy

## Types

### Standard menu

The standard menu supports a single level of navigation. Use it for a simple list of actions without additional hierarchy.

*Image: A simple standard menu with text-only items: Add Pin, Share Images, Share Location, Export Map.*

Standard menu without icons, navigation elements, or shortcuts

### Menu with submenus

A menu with submenus supports nested navigation, allowing related actions to be grouped without overcrowding a single level. Submenus help organize the menu items logically, but the number of levels should be limited to keep navigation clear and easy to use.

*Image: Menu with nested submenus with multiple levels of navigation.*

Menu with submenus

### Menu with icons

A menu that uses icons alongside text labels enhances visual recognition and usability. When icons are included, ensure consistent spacing is maintained across all menu items to preserve alignment and improve readability.

*Image: Menu with icons displayed next to text labels Sort, Settings, Show Chart.*

Menu with icons

### Menu with shortcuts

A menu with shortcuts supports access to items using key combinations.

*Image: Menu with icons displayed to the left of the text labels Sort, Settings, Show Chart and keyboard shortcuts displayed to the right of the first two (Sort and Settings) \- Ctrl\+3 and Ctrl\+.*

Menu with shortcuts

### Menu with single- and multi-select items

When there is need to show which option or options are active within a group of related menu items, a menu with single- or multi-selection can be used.

**A. Menus with single-select items** allow users to select only one item at a time. Selecting a new item automatically deselects the previously selected one.\
**B. Menus with multi-select items** allow users to select or deselect several items at a time.

*Image: Side-by-side examples of single-selection menu and multi-selection menu showing check marks on the first and third items.*

Menu with single- (A) and multi-select (B) items

### Context menu

The menu component can be used as a context menu, providing similar behavior to a standard menu. Right-clicking opens the context menu with actions relevant to the selected item or focused area.

*Image: Context menu opened on a UI element showing available actions: Add Pin, Share Images, Share Location, Export Map.*

Context menu

### Menu item options

A menu item can include an icon, text, a shortcut, or a selection indicator.

The menu item supports displaying both a shortcut and a checkmark. If a navigation arrow is present, the shortcut and checkmark are not displayed.

**A:** Text only\
**B:** Text and navigation indicator\
**C:** Text and shortcut\
**D:** Text and checkmark\
**E:** Text, shortcut, and checkmark

All menu items options can be displayed with or without an icon.

*Image: Grid showing all menu item variants: text only, with navigation indicator, keyboard shortcut, checkmark, and combination of text, shortcut and checkmark, alongside another column of the same variants starting with an icon.*

Menu item options

## States

### Component states

The menu item supports two component states: enabled and disabled.

**A. Enabled:** Displays the interactive state.\
**B. Disabled:** Displays a non-interactive state.

*Image: Menu items in enabled (regular) and disabled (grayed out) states.*

Component states

For more information, see [Component States](../foundations/interaction/states/interaction-foundations-component-states.md).

### Interaction states

The menu item has three interaction states: regular, hover, and down.

**A. Enabled:** Displays the default state.\
**B. Hover:** Displays the hover state when the cursor is over an enabled menu item.\
**C. Down:** Displays the down state while the menu item is pressed.

*Image: Menu items showing regular, hover, and down (pressed) interaction states.*

Interaction states

For more information, see [Interaction States](../foundations/interaction/states/interaction-foundations-interaction-states.md).

### Focus state

The focus state indicates which element is focused. Keyboard and assistive technology users rely on the focus state to follow the interaction.

**Focus** state appears as an additional border around the menu item. Disabled menu items (B) can also receive focus.

*Image: Focused menu items in enabled and disabled states with visible focus border.*

Focused menu item in enabled (A) and disabled (B) state

For more information, see [Focus States](../foundations/interaction/states/interaction-foundations-focus-states.md).

### Selection states

The menu has two types of selection states, depending on the menu item used: a navigation item or an item with a checkmark.

#### Selection states of navigation menu item

**A. Unselected** is the default state of the navigation menu item.\
**B. Selected** indicates the menu item that triggered the submenu.\
**C. Selected hover** displays the hover state for a selected item.

*Image: Selection states for navigation items (unselected, selected, selected hover).*

Selection states of menu navigation item

#### Selection states of checkmark menu item

**A. Unselected** is the default state of selectable menu item.\
**B. Selected** indicates that the menu item with checkmark was selected.

*Image: Menu items showing unselected and selected (checkmark) states.*

Selection states of menu item without and with a checkmark

For more information, see [Selection States](../foundations/interaction/states/interaction-foundations-selection-states.md).

## Behavior and Interaction

### Level navigation

**A:** Hovering applies hover and focus states.\
**B:** Hovering over an item with a navigation indicator applies selected hover and focus states, and opens the submenu.

*Image: Two step sequence showing hover (A) and submenu (B) opening behavior.*

Level navigation

**C:** Hovering over an item with a navigation indicator from the submenu applies selected hover and focus states, and opens the second submenu.

*Image: Nested navigation menus showing a second submenu opened when the user hovers over Menu Item 3.2, applying selected, hover, and focus states.*

Navigation with second submenu

### Mouse interaction

#### Opening a menu

Users can open a menu by selecting a calling element (for example, a menu button) or by triggering a context menu. In both cases, the menu item automatically receives focus when the menu opens.

*Image: Two-step sequence showing a menu button being clicked and a menu button with an open menu below with items Paste, Paste Special, Paste as Plain Text and Paste as Hyperlink.*

Opening a menu

*Image: Two-step sequence showing a context menu opening after the user clicks inside a content area, displaying the options Paste, Paste Special, Paste as Plain Text, and Paste as Hyperlink.*

Opening a context menu

#### Closing a menu

The menu closes after selecting an item, clicking outside the menu, or interacting with the calling element. This behavior also applies to the context menu.

*Image: Menu item being selected, triggering action and closing the menu.*

Closing a menu with triggering an action

*Image: Two-step sequence showing a menu button with an open menu below it and a mouse clicking outside the menu to close it without selecting an item.*

Closing a menu without triggering an action

### Touch interaction

On touch devices, the behavior matches mouse interaction without the hover state. Users can interact via tap and long tap gestures.

#### Opening a menu

When tapping the calling element, the menu opens and focus state automatically sets to the first menu item.

*Image: Two-step sequence showing a Paste menu button being tapped followed by a paste menu button with an open menu below it.*

Opening a menu

#### Opening a context menu

Long tapping the calling element opens the context menu. Focus moves to the first menu item.

*Image: Long-tap gesture opening a context menu.*

Opening a context menu

For more information, see [Gestures](../foundations/interaction/gestures.md).

### Tooltips

Provide a tooltip when the menu item text is truncated or requires clarification.

*Image: Menu item with truncated text showing a tooltip on hover.*

Truncated menu item with a tooltip

For more information, see [Using Tooltips](../foundations/best-practices/ui-elements/using-tooltips.md).

## Responsiveness

The menu width adjusts to its content.

*Image: Menus adjusting width based on content length.*

Menu with different widths depending on the menu items’ length

The menu supports cozy and compact content densities.

**A: Compact** content density minimizes control dimensions to display additional information within the interface, optimizing usability for mouse and keyboard interactions.\
**B: Cozy** content density offers expanded control dimensions designed for intuitive fingertip interaction, ensuring optimal usability on touch-enabled devices.

*Image: Side-by-side four item menus shown in compact and cozy menu densities.*

Menu with compact (A) and cozy (B) content densities

For more information, see [Content Density](../foundations/visual/cozy-compact.md).

On mobile devices, the menu opens in full-screen mode to enhance usability. This layout allows the application to display a menu title, giving users clean context. To close the menu, users can tap the *Cancel* button in the footer.

*Image: Full-screen mobile menu with title and Cancel button in the footer.*

Menu on mobile device

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.

For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following keyboard combinations are supported by the menu component.

| Key Combination | What it Does |
|---|---|
| **Space** or **Enter** | If the consuming control has the focus, opens the menu. Focus is then set to the first menu item in the list.<br>If focus is on an item with no sub menu, triggers the corresponding action. If the focus is on an item with submenu, toggles the expand state of the current menu item. Does not trigger any action, keeps focus on the current menu item. |
| **F10** | Accesses application-based main menus. |
| **Shift \+ F10** | Accesses context menus. |
| **Alt \+ Down Arrow** or<br>**Alt \+ Up Arrow** or **F4** | Opens the menu if the consuming control has the focus. |
| **Left Arrow** | If the menu has only one level, moves focus one item up.<br>If the menu has more than one level, moves focus to the last focused item of the previous menu level. |
| **Right Arrow** | If the menu has only one level, move focus one item down.<br>If the current focused item has a sub menu, opens the sub menu and moves focus to the first item of this sub menu. |
| **Home** | Move focus to the first enabled item within the same menu level. |
| **End** | Move focus to the last enabled item within the same menu level. |
| **Shift \+ Enter** or<br>**Shift \+ Space** | Triggers the action, but the menu remains open. |
| **Shift** | On pressed Space/Enter, additionally pressing Shift/Esc releases the menu without triggering the associated action. |
| **Esc** | If focus is on the first-level menu, the menu closes without triggering a menu item. If the focus is on any other level, the corresponding level is closed and the focus is moved one level up. |

### Screen reader support

For additional details on screen reader support and Accessible Rich Internet Applications (ARIA), see UI5 Screen Reader Support and WAI-ARIA-Authoring.

## Content

### Wrapping and truncation

Display the full menu item text when possible. To accommodate this, the menu width can expand up to a predefined maximum. If space is limited, the text may be truncated. Menu items do not support text wrapping.

*Image: Menu with three items, including a long truncated label in the second menu item.*

Menu with different widths depending on the menu items’ length

For more information, see [Wrapping and Truncation](../foundations/interaction/wrapping-and-truncation.md).

### Localization

The menu and menu item support left-to-right (LTR) and right-to-left (RTL) reading directions.

*Image: Menu in a left-to-right layout showing menu items with left-aligned icons and a submenu arrow aligned to the right.*

*Menu – left-to-right*

*Image: Menu in a right-to-left layout showing menu items with right-aligned icons and a submenu arrow aligned to the left.*

*Menu – right-to-left*

## Framework Comparison

There are no differences between SAPUI5 and SAP Web Components regarding the component’s behaviors and framework-specific patterns.

## Related Links

#### Guidelines

**Components**\
[Button](button.md)\
[Menu Button](button.md)\
[Split Button](button.md)\
[Segmented Button](segmented-button.md)
