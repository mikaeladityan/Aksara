# Card

Cards are containers for different types of app content. They provide an entry-level view of the most pertinent app data for a given topic or issue.

## Usage

### Intro

Cards are containers for different types of app content. They provide an entry-level view of the most pertinent app data for a given topic or issue.

Cards allow users to get direct insights without leaving the current screen. A card can also offer further navigation options or actions.

Card with icon and button in header

Card with interactive header

There are some predefined elements for the card header like an image (avatar component), a counter or a button, whereas the card content area can be filled with any component(s). It is also possible to show the card header only, or no header at all.

Card example with list items

Card example with table

Card example with image

Card example with header only

### When to Use

Do

Use cards:

- As an entry point to an app.
- If you want the user to focus on a single object or topic, or on a group of objects.

Don't

Don’t use cards:

- For decoration only.

### Anatomy

A card comprises two components: a header area and a content area. Both areas are optional.

#### 1\. Card Header

The card header consists of the following elements:

**A. Avatar (optional):** An image.

**B. Title**: Describes the card content.

**C. Subtitle (optional)**: You can use the subtitle to qualify the title, offer an explanation, or show a status. The use of the subtitle can differ, depending on the card type.

**D. Counter (optional)**: Displays how many items are on the card in relation to the total number of relevant items.\
Format: \[Items on Card\] of \[Total Items\]\
Example: *5 of 40*

**E. Button (optional)**: An action.

#### 2\. Card Content

You can use other web components inside the content area, such as a list, table, timeline, or the components of a form. The structure of the card depends on the type of information it contains.

*Image: Anatomy of a card*

### Behavior and Interaction

You can opt to make the header interactive and specify a click event.

Within the card content area, all the interactions depend on the components used.

Card with an interactive header

Card with an interactive UI element

### Globalization and Localization

When designing an application, bear in mind that cards can also be used with right-to-left languages, such as Arabic or Hebrew. In this case, the UI of the card header is mirrored in both display and edit modes.

The globalization and localization behavior for the component within the card content area is defined by the guideline of corresponding component itself.

RTL view for card with list items

### Related Links

##### Components

- [Avatar](avatar.md)
- [Button](button.md)
- [List](list-web-component.md)
- [Table](table-web-component.md)

## Style

### Accessing the component in the SAP Web UI Kit

The SAP Web UI Kit represents the visual appearance of the component. Design characteristics such as color, metrics and general states can be directly inspected. All the variants of the component can be turned on and off when used in a design file via the property list on the right side of the canvas.

### Related Links

[Design Language Basics](../foundations/visual/look-feel-and-wording.md)

Check the Visual Foundations section for design language essentials.
