# Numeric Input

The numeric input allows users to enter numeric values by typing directly into the input field.

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

The numeric input allows users to enter numeric values by typing directly into the input field. The value can also be changed in predefined steps using the keyboard or the mouse wheel.

*Image: A numeric input field in the focused state, displaying the value '100'.*

Numeric input component

### Component availability

This component is available in the following libraries:

|  |  |  |
| --- | --- | --- |
|  |  |  |
|  |  |  |
|  |  |  |

| Library | Technical Name | Identifier |
| --- | --- | --- |
| SAPUI5 Demo Kit | sap.m.NumericInput | :badge, info, large, \_, SAPUI5: |
| SAP Web Components | ui5-numeric-input | :badge, info, large, \_, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Numeric Input | :badge, info, large, \_, Figma: |

## When to Use

**Do**

Use the numeric input to:

- Enter amounts, quantities, or other numeric values by typing them directly or by using keyboard.
- Enter values that need a defined range, precision, or format (for example, a minimum and maximum value, a set numeric of decimal places, or thousands separators).

**Don't**

Do not use the numeric input to:

- Enter a fixed numeric (for example, a postal code, phone numeric, or ID). Use a regular [input](input-field.md) field instead.
- Adjust values mainly in small, defined increments using visible controls (for example, in a shopping cart). Use a [step input](step-input.md) instead.
- Enter dates or times. Use a [date picker](date-picker.md), [date range selection](date-range-selection.md), [time picker](time-picker.md), or [date/time picker](datetime-picker.md) instead.

**Top tip:**

- Define a step size that specifies the numeric by which the value of the numeric input is increased or decreased.
- Set an initial value that provides a meaningful basis for the user to enter a numeric.
- Set minimum and/or maximum values to define an allowed range and have the entered value validated.
- Define the value precision to match the expected numeric of decimal places.
- Consider when entered values are supposed to be validated, and have them validated either live or with a delay.
- Always use a visible label that describes the expected value.

## Anatomy

1. **Input:** A single-line container for numeric input.
2. **Value:** A placeholder or typed text.

*Image: Anatomy diagram of a numeric input with two callout labels: (1) input, and (2) value. The field displays '50'.*

Anatomy of the numeric input

## Types

### Basic numeric input

The basic type contains only the numeric input field. This is the default and only visual configuration of the component.

A numeric input should always have a visible label, as described in the accessibility guidelines.

*Image: A basic numeric input field showing '50'.*

Numeric input

### Numeric input with description

The numeric input with description contains both a numeric input component and a description (for example, a currency or unit of measure). The width distribution between the numeric input and the description can be set by the application.

*Image: A numeric input with description: a field showing '50' and the unit description 'kg'.*

Numeric input with description

### Numeric input with label

Use numeric input with a [label](label.md) to clearly describe the expected value. Use short, descriptive label text (for example, “Amount”, “Weight”).

*Image: A numeric input with label: the label 'Amount:' above a field showing '50'.*

Numeric input with label

## States

### Component states

The numeric input has three states: enabled, disabled, and read-only.\
**A. Enabled:** The component is interactive, and the user can use it to perform the action assigned to it.\
**B. Disabled:** The component cannot be used by the user at this time.\
**C. Read-only:** The component cannot be edited by the user at this time.

*Image: Three component states labeled A, B, and C: (A) an enabled numeric input showing '50', (B) a disabled field showing '50' with a grayed-out appearance, and (C) a read-only field showing '50' with a dashed border.*

Numeric input component states

For more information, see [Component States](../foundations/interaction/states/interaction-foundations-component-states.md).

### Interaction states

The numeric input has three interaction states: regular, hover, and active/down.\
**A. Regular:** The default state for the component.\
**B. Hover:** When the cursor of a pointing device (such as a mouse or pen) is currently placed on the component that is in an enabled state.\
**C. Active/Down:** Displayed while activating or triggering the component.

*Image: Three interaction states labeled A, B, and C: (A) a numeric input in the regular state showing '50', (B) the field in the hover state with a light blue border, and (C) the field in the focused state with a blue border.*

Numer input interaction states

For more information, see [Interaction States](../foundations/interaction/states/interaction-foundations-interaction-states.md).

### Value states

**A. None:** The component is in default state.\
**B. Negative:** Highlights an error or invalid input.\
**C. Critical:** Highlights input that might need correction or review.\
**D. Positive:** Confirms a valid input.\
**E. Information:** Signals neutral status or context without implying errors or warnings.

*Image: Five value state variants labeled A through E, each showing '50': (A) no value state, (B) negative with a red border, (C) critical with an orange border, (D) positive with a green border, and (E) information with a blue border.*

Numeric input value states

For more information, see [Value States.](../foundations/interaction/states/interaction-foundations-value-states.md)

### Value states and value state message

A value state text can be defined, which is displayed below the numeric input when it is active and has either a **negative**, **critical**, or **information** value state.\
**A. None:** The component is in active state.\
**B. Negative:** Highlights an error or invalid input that needs to be corrected.\
**C. Critical:** Indicates a warning that may require user attention but is not an error.\
**D. Positive:** Confirms valid input or successful completion.\
**E. Information:** Signals neutral status or context without implying errors or warnings.

*Image: Five value states with messages labeled A through E: (A) a neutral field showing '50', (B) a negative field showing '50' with the message 'Value exceeds the maximum of 40', (C) a critical field showing '50' with the message 'Items are sold in packs of 3.', (D) a positive field showing '50', and (E) an information field showing '55' with the message '50 or more items need approval.'*

Numeric input value states with a message

For more information on the validation of values in the numeric input, see the article on [Form Field Validation](form-field-validation.md).

### Focus states

The focus state determines which component receives the user input when using an input device like a keyboard.\
**A. Unfocused:** State is applied to all elements which are not focused.\
**B. Focused:** State is visualized by an additional border that the numeric input receives. In Morning and Evening Horizon, the focus visualization for the numeric input is identical to the active state.

*Image: Two focus states labeled A and B: (A) a numeric input in the regular state showing '50', and (B) the field in the focused state with a blue border.*

Numeric input focus states

For more information, see [Focus States](../foundations/interaction/states/interaction-foundations-focus-states.md).

## Behavior and Interaction

The numeric input always displays a value when not in active state. The value is a rational numeric. The default value is 0\. If a minimum or maximum value is defined, the default value is the closest value to 0\.

### Changing the value

Users can change the value in several ways:

- By typing a numeric directly into the input field.
- By using keyboard shortcuts (Up or Down arrows, Page Up or Page Down).
- By scrolling with the mouse wheel while the input is focused.

Clicking the input field places the cursor inside it and allows direct editing. The current value is selected on focus. When an invalid value is entered, it remains visible in the input field and an error state is shown. On pressing **ESCAPE**, the value reverts to what it was.

#### Changing the value by scrolling with the mouse wheel

The user interacts with the numeric input by clicking into the field and typing a value directly. Scrolling while the field is focused increases or decreases the value by one step.

**Increasing the value**

**A.** The numeric input is in the regular state. The step size is 5\.\
**B.** Left-clicking on the input field. The active/focus state is applied to the input field, and the cursor appears.\
**C.** Scrolling up with the mouse wheel while hovering over the numeric input. The value is increased by one step.

*Image: Three steps labeled A, B, and C: (A) a numeric input in the regular state showing '50', (B) the field in the focused and hover state, and (C) the field showing '55' after a mouse wheel up.*

Increasing the value by scrolling with the mouse wheel

**Decreasing the value**

**A.** The numeric input is in the regular state. The step size is 10\.\
**B.** Left-clicking on the input field. The active/focus state is applied to the input field, and the cursor appears.\
**C.** Scrolling down with the mouse wheel while hovering over the numeric input. The value is decreased by one step.

*Image: Three steps labeled A, B, and C: (A) a numeric input in the regular state showing '50', (B) the field in the focused state, and (C) the field showing '40' after a mouse wheel down.*

Decreasing the value by scrolling with the mouse wheel

### Maximum and minimum values

The numeric input can be configured with minimum and maximum values to control the valid range of inputs.

Minimum and maximum values can be set as rational numbers. When the value reaches the minimum or maximum, the Up or Down keyboard shortcuts are disabled at that boundary. If a value outside the range is entered, an error state appears. When adding or subtracting a step size would exceed the minimum or maximum, the value is set to the minimum or maximum instead.

## Responsiveness

The width of the numeric input is set to 100% by default. Numeric inputs can be used in forms, tables and so on, where the width is determined by the form element or container that the input field is embedded in. If required, a fixed width can be set by an application. If the value exceeds the width of the numeric input, it truncates.

*Image: Three numeric input fields at different widths: a narrow field with a truncated value '200,00...', a medium field showing '200,000', and a wide field showing '200,000'.*

Numeric input responsiveness

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.

For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following keyboard combinations are supported by the SAPUI5 numeric input component.

| Key combination | What it does |
| --- | --- |
| **Tab** | The focus moves to the input field. The current value is selected. |
| **Shift \+ Tab** | On enter, move focus to the numeric input. The current value is selected. On leave, take over the changes and move focus to the previous element in the tab chain before the numeric input. |
| **0 to 9 or \+ or \- or . or ,** | Values are typed by using the dedicated keyboard keys 0, 1, 2, ..., 9, the plus and minus sign as well as the period and comma as separators. |
| **Arrow Up** | Increases the value by one step size. |
| **Arrow Down** | Decreases the value by one step size. |
| **Page Up or Shift \+ Arrow Up** | Increases the value by one large step size. |
| **Page Up or Shift \+ Arrow Down** | Decreases the value by one large step size. |
| **Shift \+ Page Up or Shift \+ Ctrl \+ Arrow Up** | Sets the value to the maximum (if defined). |
| **Shift \+ Page Up or Shift \+ Ctrl \+ Arrow Down** | Sets the value to the minimum (if defined). |

### Screen reader support

For details on screen reader support and Accessible Rich Internet Applications (ARIA), see the UI5 Screen Reader Support and WAI-ARIA Authoring.

## Content

### Value and placeholder

The numeric input always displays a value when not in active state. The value is a rational number.\
The default value is 0\. If a minimum or maximum value is defined, the default value is the closest value to 0\. While the numeric input is in active state and the value has been cleared, placeholder text can be displayed.\
**A.** Active state and value.\
**B.** Cleared value by pressing *Delete*, placeholder appears.\
**C.** Pressing *Enter* returns the default value 0\.

*Image: Three steps labeled A, B, and C: (A) a numeric input showing '0', (B) the field in the focused empty state with the placeholder text 'Enter Amount', and (C) the field returning to '0' after losing focus.*

Numeric input – value and placeholder

### Step size

A step size can be set. It is defined as a rational number that is added to or subtracted from the current value when the value is increased or decreased via keyboard or scroll.\
**Step size = 5**\
**A.** Active state and value.\
**B.** Increased value (first iteration).\
**C.** Increased value (second iteration).\
**D.** Decreased value (third iteration).

*Image: Four steps labeled A through D: (A) a focused numeric input showing '3', (B) the field at '8' after one step increment, (C) the field at '13' after a second step increment, and (D) the field at '8' after one step decrement.*

Numeric input – step size

### Larger step size

A larger step size can be set. It is defined as a rational number. When pressing Page Up or Page Down, the current value is increased or decreased by the product of the step size and the larger step size.\
**Larger step size = 3 (3x5)**\
**Step size = 5**\
**A.** Active state and typed value.\
**B.** Increased value (first iteration).\
**C.** Increased value (second iteration).\
**D.** Increased value (third iteration).\
**E.** Decreased value (fourth iteration).

*Image: Five step positions labeled A through E: a numeric input showing (A) '0', (B) '5', (C) '20', (D) '35', and (E) '20'.*

Numeric input – larger step size

### Step mode

The step mode defines how the resulting new value is calculated. There are two options:

#### Addition and subtraction

When increasing or decreasing the value by a step size, the new value results from adding or subtracting the current value and the step size.\
**Step size = 5**\
**A.** Active state and typed value.\
**B.** Increased value (first iteration).\
**C.** Decreased value (second iteration).

*Image: Three steps labeled A, B, and C: (A) a focused numeric input showing '3', (B) the field at '8' after one step increment, and (C) the field returned to '3' after one step decrement.*

Numeric input step mode – addition and subtraction

The step mode defines how the resulting new value is calculated. There are two options: When increasing or decreasing the value by a larger step size, the new value results from adding or subtracting the current value, and the product resulting from the multiplication of the step size and the larger step size.\
**Step size = 5**\
**Larger step size = 3**\
**A.** Active state and typed value.\
**B.** Increased value (first iteration).\
**C.** Decreased value (second iteration).

*Image: Three steps labeled A, B, and C: (A) a focused numeric input showing '3', (B) the field at '18' after one larger step increment, and (C) the field returned to '3' after one step decrement.*

Numeric input step mode – addition and subtraction

#### Multiple

When increasing or decreasing the value by a step size, the new value results from increasing or decreasing the current value to the closest number that is divisible by the step size.\
**Step size = 5**\
**A.** Active state and typed value.\
**B.** Increased value (first iteration).\
**C.** Decreased value (second iteration).

*Image: Three steps labeled A, B, and C: (A) a focused numeric input showing '3', (B) the field at '5', and (C) the field at '0'.*

Numeric input step mode – multiple

When increasing or decreasing the value by a larger step size, the new value results from increasing or decreasing the current value to the closest number that is divisible by the multiplication of the step size and the larger step size. Step mode multiple only works when both the step size and larger step size are integers.\
**Step size = 5**\
**Larger step size = 3**\
**A.** Active state and typed value.\
**B.** Increased value (first iteration).\
**C.** Decreased value (second iteration).

*Image: Three steps labeled A, B, and C: (A) a focused numeric input showing '3', (B) the field at '15', and (C) the field at '0'.*

Numeric input step mode – multiple

### Validation mode

The value of the numeric input can be validated either after a delay or live on each keystroke.

#### Delayed

The value of the numeric input is validated only after the user presses the *Enter* key or after the focus leaves the numeric input.\
**Maximum value = 50**\
**A.** Active state and maximum value.\
**B.** Pressing “0” on the keyboard.\
**C.** Pressing *Enter* on the keyboard.

*Image: Three steps labeled A, B, and C: (A) a focused numeric input showing '3', (B) the field showing '500', and (C) the field in the error state showing '500' with a red border and the message 'Maximum value of 50'.*

Numeric input validation mode – delayed

#### Live

The value of the numeric input is validated immediately after each keystroke.\
**Maximum value = 50**\
**A.** Active state and maximum value.\
**B.** Press “0” on the keyboard.

*Image: Two steps labeled A and B: (A) a focused numeric input showing '500', and (B) the field in the error state showing '500' with a red border and the message 'Maximum value of 50'.*

Numeric input validation mode – live

**Info:**

In the current SAPUI5 implementation, this feature affects the validation of minimum and maximum values, but it does not impact the value precision.

### Value precision

The number of digits after the decimal point can be defined as a natural number, including 0\. When typing or pasting a value, digits exceeding the defined precision are not accepted and an error state appears briefly.

*Image: Three numeric input fields showing the value '50' with increasing decimal precision: '50', '50.5', and '50.50'.*

Numeric input with value precision

### Thousands separator

Large values are displayed using one or multiple thousands separators to enhance their readability. Digits in sets of three are grouped starting from the end, and a comma is inserted between each group. Only the integer part of the value is grouped. Depending on the locale, thousands separators other than a comma may be used.

*Image: Three numeric input fields showing number formatting with thousands separators: '1.0', '1,000.5', and '100,000,000.0'.*

Numeric input separators

### Localization

The numeric input supports left-to-right (LTR) and right-to-left (RTL) reading directions. All features work in both directions.

*Image: A numeric input field showing '50' right-aligned.*

Numeric input in left-to-right mode

*Image: A numeric input field showing '50' left-aligned.*

Numeric input in right-to-left mode

## Related Links

####

####

#### Guidelines

**Components**

[Step Input](step-input.md)\
Input\
[How To Use Semantic Colors](../foundations/best-practices/ui-elements/how-to-use-semantic-colors.md)
