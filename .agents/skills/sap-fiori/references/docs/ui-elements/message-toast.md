# Message Toast

A message toast (sap.m.MessageToast) is a small, non-disruptive popup for success messages that disappears automatically after a few seconds.

#### sap.m.MessageToast

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

The toast is a small, non-disruptive popup that confirms a successful action and disappears automatically.

Message toast

### Component availability

This component is available in the following libraries:

| Library | Technical Name | Identifier |
|---|---|---|
| SAPUI5 Demo Kit | sap.m.MessageToast | :badge, info, large, _, SAPUI5: |
| SAP Web Components | ui5-toast | :badge, info, large, _, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Toast | :badge, info, large, _, Figma: |

## When to Use

**Do**

Use the toast to:

- Display a short success message.
- Confirm a successful action.
- Display non-disruptive feedback without interrupting the user.

**Don't**

Don't use the toast to:

- Display an error or warning message.
- Prompt a user action or confirmation.
- Require users to read or acknowledge the message.
- Provide the ability to copy message content (for example, a product or transaction number); use a a [success message dialog](message-box.md) instead.

**Top tip:**

- Use a toast to display a short success message.
- Use a toast only for non-critical feedback.
- Use a toast when the message can be dismissed without user action.
- Use a success message dialog when users need to copy the message content.
- Choose a success message dialog for important information that users might need to revisit.

## Anatomy

The toast component consists of two parts:

1. **Container:** Displays the background frame that contains the message.
2. **Text:** Displays the message content.

Message toast

## Types

### Component types

The toast uses a single type and consistent design. Additional types are not supported.

Toast notification

## States

### Component states

Focus states indicate which element is currently active.

**A. Unfocused state:** Displays the default state.

**B. Focus state:** Displays an additional border around the toast.

Toast focus state

For more information, see [Component States](../foundations/interaction/states/interaction-foundations-component-states.md).

## Behavior and Interaction

### Triggering a toast

The following example demonstrates the toast trigger interaction.

**A. No toast on screen:** Default state

**B. Toast appears:** Appears automatically after a successful action without interrupting the user.

**C. Toast dismisses:** Disappears after a short duration.

Toast notification appears after a successful action and disappears after a short time.

### Selection of text

Text selection follows the same behavior as toast triggering.

## Responsiveness

The toast maintains the same size in cozy and compact modes.

Toast responsiveness

For more information, see [Content Density](../foundations/visual/cozy-compact.md).

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.

For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following keyboard combinations are supported by the SAPUI5 Toast component.

| Key Combination | What It Does |
|---|---|
| **Shift** \+ **Ctrl** \+ **M** | • Moves focus to the toast regardless of current focus.<br>• Closes the toast and returns focus to the previously focused control. |
| **Esc** | Closes the toast and returns focus to the previously focused control. |

### Screen reader support

For additional details on screen reader support and Accessible Rich Internet Applications (ARIA), see the UI5 Screen Reader Support and WAI-ARIA Authoring.

## Content

### Localization

The toast component supports both left-to-right (LTR) and right-to-left (RTL) reading directions.

Toast in left-to-right mode

Toast in right-to-left mode

## Features

### Placement

The toast supports flexible placement based on layout, workflow, and message priority.\
**Available Positions:**

- beginTop
- beginCenter
- beginBottom
- centerTop
- centerCenter
- centerBottom
- endTop
- endCenter
- endBottom

These positions align relative to the screen, a container, or a UI element.\
**Alignment variants**

The same position names also control which edge of the toast (top, center, bottom, left, or right) attaches to the target location. This enables precise positioning of the toast.\
Here are a few examples showing different positioning options:

Toast centre bottom placement

Toast end (RTL) bottom placement

### Duration

The duration setting controls how long the toast stays visible before it disappears automatically. Set the duration in milliseconds. The minimum duration is 500 ms. If a lower value is set, the toast still displays for 500 ms to ensure readability.

Toast duration

### Animation

**Close Animation Easing**

This controls how the toast animation behaves when it closes. You can choose from: ease, linear, ease-in, ease-out, or ease-in-out. Each option adjusts the animation speed.\
**Close Animation Duration**

This sets the duration of the toast closing animation in milliseconds. Set a positive value. Set the duration to 0 to disable the animation.

## Framework Comparison Overview

There are no differences between SAPUI5 and SAP Web Components regarding thе component's behaviors and framework-specific patterns.

## Related Links

#### Guidelines

**Components**\
[Dialog](dialog.md)\
[Messaging](../foundations/best-practices/global-patterns/messaging/messaging.md)\
[Message Box](message-box.md)
