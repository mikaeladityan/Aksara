# Step Input

The step input component allows the user to change the input value in predefined increments (steps).

## Usage

### Intro

The step input component allows the user to change the input value in predefined increments (steps).

*Step input – live example*

### When to Use

Do

Use the step input component:

- To adjust amounts, quantities, or other values quickly.
- To adjust values for a specific step (for example, in a shopping cart).

Don't

Don’t use the step input component:

- To enter a static number (for example, postal code, phone number, or ID).
- To display a value that rarely needs to be adjusted and does not pertain to a particular step.
- To enter dates or times.

### Anatomy

The step input component consists of:

1. **Icon buttons** to decrease or increase the value
2. An **input field**

*Image: Step input anatomy*

### Types

The value in the input field can be aligned left, centered, or aligned right (default). To make it easier to compare numbers, we recommend using right alignment.

You can also use a label with the step input component.

*Step input with right-aligned value (default) – live example*

*Step input with centered value – live example*

*Step input with label*

### Behavior and Interaction

The user changes the value by clicking the increase/decrease buttons, by typing a number, or by scrolling. The buttons increase or decrease the value by the increment (step) you specify.

#### Initial Value

The input field always contains a value. You can set the initial value or leave the default initial value of 0\.

You can also add a placeholder text, which is visible when the value is deleted and the step input is active.

*Step input with initial value set to 1 and placeholder – live example*

#### Value Precision

The step input component supports decimal values. You can specify the number of digits displayed after the decimal point.

*Step input with value precision set to 1 decimal place – live example*

#### Minimum and Maximum Values

You can specify minimum and maximum values. When the minimum or maximum value is reached, the corresponding increase/decrease button and up/down keyboard navigation are disabled.

If the user manually enters a value that is outside the permitted range, the step input component displays an error state and message.

*Step input with a minimum value of -10 and a maximum value of 10 – live example*

### Related Links

##### Components

- [Input](input-field.md)

## Style

### Accessing the component in the SAP Web UI Kit

The SAP Web UI Kit represents the visual appearance of the component. Design characteristics such as color, metrics and general states can be directly inspected. All the variants of the component can be turned on and off when used in a design file via the property list on the right side of the canvas.

### Related Links

[Design Language Basics](../foundations/visual/look-feel-and-wording.md)

Check the Visual Foundations section for design language essentials.
