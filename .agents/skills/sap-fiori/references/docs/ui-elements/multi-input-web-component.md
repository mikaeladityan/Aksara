# Multi Input

A multi input allows the user to enter multiple values, which are displayed as tokens.To help the user enter a valid value, you can enable the suggestions feature and the value help option.

## Usage

### Intro

A multi input allows the user to enter multiple values, which are displayed as tokens.

To help the user enter a valid value, you can enable the suggestions feature and the value help option.

*Multi input*

### When to Use

Do

Use the multi input:

- To provide the value help option to help users select or search for multiple business objects.
- To let users select multiple ranges (with the value help).
- To enable users to add custom values.

Don't

Don’t use the multi input:

- To choose multiple options from a large list.
- If there is not enough space available on the screen.
- To choose only one option from a list.

### Anatomy

1. **Tokens:** Show individual selected values.
2. **Input field:** Area for displaying tokens and typing text.
3. **Value help icon:** Trigger for opening a value help dialog.

*Image: Anatomy of a multi input*

### Types

#### With Tokens

##### Predefined Tokens Only

The user can write text in the input field that does not correspond with the predefined values in the list, but a token isn’t created and the text just appears in the input field.

*Multi Input with predefined tokens*

##### Including Token Creation

The user can write text in the input field that does not correspond with the predefined values in the list and create tokens with this text.

*Create token from value entered*

#### With Value Help Icon

You can add a value help icon in the input field to trigger a separate value help dialog for selecting the values. The dialog must be implemented separately.

*Basic multi input with value help icon*

### Behavior and Interaction

#### Select/Enter Values

To add values to the multi input, users can:

1. Start typing and **select a value** from the dropdown list. The selected values appear as tokens.
2. Type a text and press **Enter** to add a new value. This **creates a new token** with the typed text.

If there isn’t enough space to display all the tokens, an overflow button appears (*n More*, or *n Items*).

The user can only enter a value once. The multi input displays an error if the same token is selected twice.

*Select/Enter Values*

#### View/Adjust Selection

If tokens are hidden in the overflow, clicking *n More* or *n Items* **displays all the selected values**.

To **remove an item from the selection**, users can

- Click the “X” icon in the token.
- Focus on the token to select it and use the keyboard delete key to remove the token.

*Multi input with multiple tokens*

### Globalization and Localization

The multi input supports left-to-right (LTR) and right-to-left (RTL) reading directions.

*Multi input \- LTR and RTL reading directions*

### Related Links

##### Components

- [Input](input-field.md)
- [Select](select-web-component.md)
- [Combobox](combo-box-web-component.md)
- [Multi Combobox](multi-combo-box-web-component.md)

## Style

### Accessing the component in the SAP Web UI Kit

The SAP Web UI Kit represents the visual appearance of the component. Design characteristics such as color, metrics and general states can be directly inspected. All the variants of the component can be turned on and off when used in a design file via the property list on the right side of the canvas.

### Related Links

[Design Language Basics](../foundations/visual/look-feel-and-wording.md)

Check the Visual Foundations section for design language essentials.
