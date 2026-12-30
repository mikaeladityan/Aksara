# Buttons - Overview

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../../../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

Buttons are UI components used to trigger actions. Different button types help communicate purpose and importance. Their appearance adapts based on user interaction, context, and task requirements.

In the SAP Design System for Web, action triggering is supported by the following components:

- Button
- Toggle Button
- Segmented Button
- Menu Button

Each component supports a different interaction pattern and use case. Use this overview to choose the appropriate component for your use case.

## Variants

### Button

A UI component used to trigger a single action.

- **Use when:** Users need a clear, direct action such as *Save*, *Cancel*, or *Next*.
- **Behavior:** Completes a single action immediately.
- **Example:** *Submit* button on a form.

*Image: Button with blue text and a gray border, labeled Button.*

Button

For complete guidance, see the [Button](../../../ui-elements/button.md).

### Toggle Button

A button that switches between active and inactive states.

- **Use when:** Users need to activate or deactivate a feature.
- **Behavior:** Supports active (pressed) and inactive (unpressed) states.
- **Example:** *Bold*, *Italic*, or *Underline* formatting in an editor.

*Image: Two toggle buttons showing inactive and active states, with the first button displayed on a white background and the second on a blue background.*

Toggle button

For complete guidance, see the [Toggle Button](../../../ui-elements/toggle-button.md).

### Segmented Button

A UI component that groups related buttons into multiple selectable or deselectable segments.

- **Use when:** Users need to switch between mutually exclusive modes or views.
- **Behavior:** Displays the view or mode for the selected option.
- **Example:** Switching between Month, Week, or Day views.

*Image: Segmented button containing Button 1, Button 2, and Button 3, with Button 2 selected and displayed on a blue background.*

Segmented button

For complete guidance, see the [Segmented Button](../../../ui-elements/segmented-button.md).

### Menu Button

A button that opens a menu containing a list of related actions.

- **Use when:** Users need a single trigger displaying several related actions.
- **Behavior:** Opens a dropdown menu after released from the press.
- **Example:** *Paste* menu button containing in its menu *Paste*, *Paste as Plain Text,* and *Paste as Hyperlink* actions.

*Image: Menu button labeled Menu Button with a downward-pointing dropdown arrow.*

Menu button

For complete guidance, see the [Menu Button](../../../ui-elements/menu-button.md).

## Component Usage Guidance

| Component | Use when... | Behavior | Example |
|---|---|---|---|
| **Button** | Triggering a single action. | Completes a single action immediately. | *Save* in a form, *Cancel* in a dialog. |
| **Toggle Button** | Activating or deactivating a feature. | Stays active (pressed) or inactive (unpressed). | “Bold” or “Italic” formatting in a text editor. |
| **Segmented Button** | Switching between mutually exclusive modes or views. | Supports typing a date in the input or selecting a date. | Switching between “Week” or “Day”. |
| **Menu Button** | Displaying multiple related actions through a single trigger. | Opens a dropdown menu with options. | *Paste* menu button containing in its menu *Paste*, *Paste as Plain Text*, and *Paste as Hyperlink* actions. |

For detailed design guidelines, see the individual pages for each component variant.

## Related Links

#### Guidelines

**Components**\
[Button](../../../ui-elements/button.md)\
[Toggle Button](../../../ui-elements/toggle-button.md)\
[Segmented Button](../../../ui-elements/segmented-button.md)\
[Menu Button](../../../ui-elements/menu-button.md)
