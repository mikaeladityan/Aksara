# Title

The title control is a simple, large-sized text containing additional semantic information for accessibility purposes.

## Intro

The title control is a simple, large-sized text containing additional semantic information for accessibility purposes.

The difference between a title and a manually styled heading is that the title can be used by assistive technologies such as screen readers to create a hierarchical site map for faster navigation.

The title is used, for example, by [panel](panel.md), [toolbar](toolbar-overview.md), or [list](list-overview.md) components.

*Example of a title*

## When to Use

**Do**

Use the title if:

- You want to set the title above a table or form.
- You want to show text in the page header.

**Don't**

Don’t use the title if:

- The text is inside a text block.
- The text is inside a form element.

## Anatomy

1. **Title Text:** A prominent heading that identifies the current view, section, or item. It is visually distinct and helps users quickly understand the structure and main topic of the content.

*Anatomy of a title*

## Types

### Header Levels

Six semantic header levels are available, ranging from H1 (highest) to H6 (lowest). The higher the level and the larger the font size, the more important the title is.

Even if titles appear in a different order or size for design reasons (for example, H1 = 20 and H3 = 30), it’s important to assign them to the correct heading levels (like H1, H2, H3). This helps screen readers understand the structure of the page and guide users through the content properly.

*Title variants for different header levels*

The style of each header level depends on the theme being used and the specific use case. As a result, different styles may be used for titles with the same header level.

*Header levels with different header styles*

### Title as a Link

A title can also be used as a link.

*Title on different title level as a link.*

**Hint:**

To add a link to the title:

- Use the content aggregation.
- Add a [link](link.md) to it.

The content aggregation accepts any control that implements the sap.ui.core.ITitleContent interface.

## Responsiveness

You can define whether the text should wrap or truncate directly (property: wrapping). If hyphenation or truncation is not set, the text of the title is wrapped word by word.

For more information on using wrapping and truncation, see [Wrapping and Truncating Text](../foundations/writing-and-wording/ux-writing/wrapping-and-truncating-text.md).

*Truncated title*

*Wrapped title*

### Hyphenation

The title control also supports hyphenation for wrapped texts (property: wrappingtype = Hyphenated). Switching on hyphenation activates it for all languages that have hyphenation support.

*Wrapped, hyphenated title*

**Guideline:**

- When using the title in the [dynamic page header](../page-types/page-layouts/dynamic-page-layout.md), use wrapping in expanded mode and truncation in collapsed mode.
- In other places, such as toolbars or dialog headers, do not use wrapping. Truncate the title instead.

## Localization

The title control supports left-to-right (LTR) and right-to-left (RTL) reading directions.

*Title – left-to-right*

*Title – right-to-left*

## Related Links

#### Elements and Controls

- [Toolbar](toolbar-overview.md) (guidelines)
- [Panel](panel.md) (guidelines)
- [List](list-overview.md) (guidelines)
