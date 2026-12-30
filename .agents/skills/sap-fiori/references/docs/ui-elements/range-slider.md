# Range Slider

A range slider is a user interface component that enables the user to select a value range within a predefined numerical interval.

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

A range slider is a UI component that lets users select a value range within a predefined numeric or non-numeric interval.

*Image: Range slider with two handles on a track, blue active segment between them.*

*Range slider*

### Component availability

The component is available in the following libraries:

| Library | Technical Name | Identifier |
|---|---|---|
| SAPUI5 Demo Kit | sap.m.RangeSlider | :badge, info, large, _, SAPUI5: |
| SAP Web Components | ui5-range-slider | :badge, info, large, _, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Range Slider | :badge, info, large, _, Figma: |

## When to Use

**Do**

Use the range slider to:

- Let users select a minimum and maximum value within a predefined numeric or non-numeric interval.
- Display and adjust settings such as volume, brightness, saturation, or contrast.

**Don't**

Don’t use the range slider to:

- Select a single value within a predefined range. Use the [slider](slider.md) instead.

**Top tip:**

- Choose an appropriate size for the range slider that matches the use case.
- Use stepped increments to allow users to select from predefined intervals.
- Ensure values are clearly labeled to provide context and enhance usability.
- Display the current value as the user interacts with the slider.

## Anatomy

1. **Start point:** Minimum value of the slider range.
2. **Track (active or inactive):** Shows the full slider range. The active track represents the selected portion of the range, while the inactive track shows the unselected areas outside of it.
3. **Value indicators (optional):** Display the current values and can switch to input fields for direct editing.
4. **Tick marks (optional):** Represent the value intervals (steps). Each tick mark corresponds to a selectable value.
5. **End point:** Maximum value of the slider range.
6. **Labels (optional):** Display the values of selected tick marks along the slider.
7. **Slider handle (left and right):** Represent the current minimum and maximum values. Each handle moves independently, and their positions may swap as the selected range changes.

*Image: Anatomy of a range slider with numbered pointers referencing its different elements \- start point, track, value indicators, tick marks, end point, labels, and slider handles that can be dragged left and right to adjust the range.*

Anatomy of a range slider

## Types

The following range slider variants are available:

### Basic range slider

A simple range slider with handles and no extra elements, such as value indicators or tick marks and labels. Lets users select a range of values between a defined minimum and maximum. The two handles can be dragged independently to adjust the start and end values of the range.

Use when a clean, minimal interface is needed, or when additional visual guidance is unnecessary.

*Image: Basic range slider with a track with start and end points, two handles and an active segment between them.*

Basic range slider

### Range slider with value indicators

The value indicators appear above the handles to show or edit the current value. Users can edit the values directly when editable indicators are enabled.

**A. Value indicators:** Display the current values above the handles.

**B. Editable value indicators:** Display the current values above the handles as input fields that users can edit directly.

*Image: Range slider with value indicators above the left and right handles in display A) and edit B) modes, showing current values.*

Range slider with value Indicators in display and edit mode

### Range slider with tick marks and labels

Tick marks appear along the track to represent predefined value steps and help users align their selections to consistent intervals. Labels can be added to certain tick marks to display their corresponding values.

Use this variant when the range includes predefined or incremental steps.

*Image: Range slider with tick marks and numeric labels at 0, 25, 50, 75, and 100\. Two handles define an active range between 25 and 75\.*

Range slider with tick marks and labels

### Custom scale and custom value indicators

The range slider supports custom scales with descriptive labels instead of numeric values. Keep labels concise and reduce the number of tick marks if longer labels would create clutter.

*Image: Range slider with custom value indicators and custom scale using descriptive labels instead of numbers, for example Quarter 1, Quarter 2, Quarter 3\.*

Range slider with custom scale and custom value indicators

**Hint:**

To use custom scales in a range slider, you must map them to the floats for the range slider scale.

## States

### Component states

The range slider supports two component states: enabled and disabled.

**A. Enabled:** The range slider is interactive and the user can adjust the value.

**B. Disabled:** The range slider is non-interactive and cannot be adjusted.

For more information, see [Component States](../foundations/interaction/states/interaction-foundations-component-states.md).

*Image: Range slider shown in enabled and disabled states. The enabled slider appears active and interactive, while the disabled slider is grayed out.*

Range slider component states

### Interaction states

The range slider has the following interaction states: regular, hover (on the handles and on the active track), and down.

**A. Regular:** The default state of the component.

**B. Hover on the handle:** When the cursor is over a handle, the handle highlights to indicate it can be adjusted.

**C. Hover on the active track:** When the cursor is on the active track, both handles highlight to indicate that the entire range is interactive.

**D. Down:** The state shown while a handle is pressed or being dragged.

For more information, see [Interaction States](../foundations/interaction/states/interaction-foundations-interaction-states.md).

*Image: Range slider shown in different interaction states: regular; hover on the handle, with a highlighted handle; hover on the active track, with both handles highlighted; and down, with both handles shown with a border.*

Range slider interaction states

### Focus state

The range slider supports separate focus states for the handles and the active track.

**A. On the handle:** When a handle is focused, it displays a visible border with a transparent fill, so the current value remains visible beneath it.

**B. On the active track:** When the active track is focused, a border appears around both handles and the active track, indicating that the entire range can be adjusted.

For more information, see [Focus State](../foundations/interaction/states/interaction-foundations-focus-states.md).

*Image: Range slider focus states: on handle with visible border, on active track with border around both handles and track.*

Range slider focus state

## Behavior and Interaction

### Dragging a handle to adjust values

Users can drag a handle to adjust the selected values. As the handle is moved, value indicators provide real-time feedback by displaying the current value. The behavior progresses as follows:

**A. Default state:** The range slider is in its default state. Handles are placed either at the default range values (such as 0 and 100\) or at positions defined by your application.

**B. Clicking the handle:** When a user clicks on one of the handles, it becomes transparent, ensuring the current value underneath remains visible and easy to track.

**C. Dragging the handle:** The user can drag the handle along the track to adjust the value. If value indicators are enabled, they remain visible throughout the interaction and update continuously as the user moves the handle.

Once the user releases the handle, the final value is applied to the component according to the application logic.

*Image: Three-step sequence demonstrating dragging a handle: default state, clicking handle, dragging a handle to adjust value with real-time feedback.*

Dragging a handle to adjust the selected values

### Clicking on the track to adjust values

Users can also adjust a value by interacting directly with the track itself. Clicking the inactive track moves the nearest handle to the clicked position.

**A. Start of interaction:** The range slider is in its default state with either predefined values or values that were previously modified.

**B. End of interaction:** The moment the user clicks on an inactive part of the slider track, the component identifies which handle is nearest to the clicked point and moves that handle directly to the clicked position.

The clicked point becomes the new value for that handle, updating the selected range according to the application logic.

*Image: Two-step sequence showing clicking on the inactive part of the track to move the closer handle to the clicked position.*

Clicking or tapping the track moves the closer handle to that point

### Snapping

The snapping mechanism in a range slider is based on preconfigured step intervals. When a user drags a handle or clicks on the track, the handle automatically snaps to the nearest valid value based on these intervals. This feature helps users make accurate adjustments with ease and confidence, minimizing the likelihood of errors.

**A. Start of interaction:** The user drags the handle to a new position.

**B. End of interaction:** When released, the handle automatically snaps to the nearest tick mark, and the value indicator updates accordingly.

*Image: Two-step sequence demonstrating snapping: dragging a handle and releasing it to snap to the nearest tick mark with its value indicator updating accordingly.*

Snapping to tick marks by handle dragging

### Range movement

Users can move the entire selected range at once. When a range slider has a selected range, a user can move the entire selection at once rather than adjusting each handle individually.

**A. Start of interaction:** Hovering over the active track highlights both handles, indicating that the full range can be moved.

**B. End of interaction:** From that point, the user can click and drag this highlighted section, moving the entire range (both handles simultaneously) to a new position, all while preserving the width of the selected range.

*Image: Two-step sequence showing moving entire range: hover on active track highlights both handles, dragging moves full range while preserving width.*

Moving the entire range

### Editable value indicators

If the value indicators are configured to be editable, they transform into input fields when activated, so users can directly type the desired values instead of dragging the handles.

**A. Start of interaction:** The user clicks on the input field and type the new value.

**B. End of interaction:** The user confirms the newly entered input value by pressing **Enter**. The handle automatically moves to the new position and shows the corresponding value.

*Image: Two-step sequence demonstrating editable value indicators: click to transform to input field, enter new value and hit Enter to confirm and move the handle to its new position.*

Editing the value using the value indicators

## Responsiveness

By default, the range slider takes the width of its parent container. It supports both [cozy and compact](../foundations/visual/cozy-compact.md) form factors.

### Tick marks and labels

When space is limited, tick marks and labels start hiding to prevent overlap. The first and last labels always remain visible.

**A. Original size:** All tick marks and labels are visible.

**B. Reduced size:** Some tick marks and labels are visible.

**C. Further reduced size:** A few tick marks and labels are visible.

*Image: Range slider shown in original, reduced, and further reduced sizes, with all, some, and few tick marks and labels visible. Tick marks and labels progressively hide as available space decreases, while the first and last labels remain visible.*

Responsiveness of tick marks and labels

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.

For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following keyboard combinations are supported by the SAPUI5 Range Slider component.

| Key Combination | What It Does |
|---|---|
| **Tab** | Moves the focus as follows: entire range slider, left handle, right handle. |
| **Shift \+ Tab** | Backward navigation. |
| **Up Arrow or Right Arrow or \+** | If the focus is on a handle, its value is increased by one unit. |
| **Down Arrow or Left Arrow or -** | If the focus is on a handle, its value is decreased by one unit. |
| **Ctrl \+ Up Arrow or Ctrl \+ Right Arrow or Page Up** | If the focus is on a handle, its value is increased by one larger step (for example, up to the next tick mark). |
| **Ctrl \+ Down Arrow or Ctrl \+ Down Arrow or Page Down** | If the focus is on a handle, its value is decreased by one larger step (for example, up to the next tick mark). |
| **Home**<br>**End** | If the focus is on a handle, the focus is moved to its current minimum or maximum position. |
| **Esc** | If the focus is on a handle, this handle is reverted to the value it had when it got the focus. |
| **F2** | If the focus is on a handle and text input is allowed for the input field, the focus goes to the input field and you can type directly. Pressing **Enter** triggers the update and F2 moves the focus back to the handle. |

### Screen reader support

For details on screen reader support and Accessible Rich Internet Applications (ARIA), see the UI5 Screen Reader Support and WAI-ARIA Authoring.

## Content

### Wrapping and truncation

If the content exceeds the available width, it is truncated automatically. Define an appropriate label width to maintain clarity and avoid unnecessary truncation.

*Image: Range slider with truncated tick mark labels when content exceeds the available width. The first and last labels remain fully visible, while intermediate labels are shortened with ellipses.*

Range slider with truncating labels

### Localization

The range slider supports both left-to-right and right-to-left layouts. In right-to-left mode, the track direction and handle movement mirror the reading flow.

*Image: Range slider in left-to-right (LTR) layout with values increasing from left to right.*

Range slider in left-to-right mode

*Image: Range slider in right-to-left (RTL) layout with values increasing from right to left.*

Range slider in right-to-left mode

## Framework Comparison

There are no differences between SAPUI5 and SAP Web Components regarding the component's behaviors and framework-specific patterns.

## Related Links

#### Guidelines

**Components**

[Slider](slider.md)

[Input Field](input-field.md)
