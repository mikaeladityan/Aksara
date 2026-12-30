# Wrapping and Truncating Text

## Intro

Wrapping and truncation define how text behaves when the length of the text exceeds the available space. The responsive behavior is device-independent and is the same on all form factors. Different controls make use of wrapping and/or truncation. This article provides an overview of best practices.

## Types

There are three types of responsive behavior for text that doesn’t fit onto a line:

- Wrapping
- Truncation
- A combination of wrapping and truncation

### Wrapping

Excess text moves down to the next line.

Note: If you switch on hyphenation, there is always a minimum of 3 characters at the end of the line before wrapping and at the start of the next line after wrapping.

*Image: Text wraps*

### Truncation

Excess text is cut off and is no longer visible. A truncation indicator appears at the end of the line (…).

Note: The truncation indicator for multiple lines depends on the browser line clamping support. For browsers that support it, this will be shown as ellipsis (…), whereas in other browsers, the overflowing text will just be cut off.

*Image: Text truncates*

### Wrapping and Truncation

Wrapping and truncation are combined. For example, a text might wrap over two lines and then truncate.

*Image: Combination: The text wraps over three lines and then truncates*

## Usage

Follow the best practices below to decide whether to use truncation, wrapping, or a combination of both for your use case.

### Use wrapping if:

- The information is crucial for the user.
- The user is required to read the full text (for example, in consent forms).
- You are uncertain about how important the text is for the user.
- You want to display numbers in a piece of continuous text. In this case, use the [text](../../../ui-elements/text.md) control to avoid truncated numbers.
- You are using the title control outside of [toolbars](../../../ui-elements/toolbar-overview.md), the [launchpad shell bar](../../../ui-elements/shell-bar.md), and the [dialog header](../../../ui-elements/dialog.md).
- The text for a list item is crucial for the user. In this case, use the [custom list item](../../../ui-elements/list-overview.md#custom-list-items) in combination with the [text](../../../ui-elements/text.md) control.
- You are using a [label](../../../ui-elements/label.md), [object status](../../../ui-elements/object-display-elements.md#object-status), or [link](../../../ui-elements/link.md). For these controls, use a short, precise text.

### Use truncation if:

- The text contains only secondary information. In this case, provide the user with a quick way to see the full text **with one interaction**, such as one click. An example might be a text link that opens a [popover](../../../ui-elements/popover.md) with the full text and additional information.
- The control is designed to save vertical space, and only allows one line of text with a limited width (for example, the title of a [toolbar](../../../ui-elements/toolbar-overview.md)).
- You use complex tables, such as the [grid table](../../../ui-elements/grid-table.md), [analytical table](../../../ui-elements/analytical-table-alv.md), or [tree table](../../../ui-elements/tree-table.md) to avoid performance issues.
- You use the standard list item, object list item, input list item, display list item, or action list item. Provide the truncated information in the header of the linked page. If the item has no navigation target, provide the user with another way of displaying the truncated information. One option might be to provide a text link that opens a popover with the full text and additional information, for example. Do not use a [tooltip](../../best-practices/ui-elements/using-tooltips.md#do-not-use-a-tooltip-if) to show the full text.\
  **SAP S/4HANA Only:**\
  You can opt to offer tooltips for the column headers of tables. This allows users to read the full column header text without resizing.

### Use a combination of wrapping and truncation if:

- The text is a teaser or serves as an appetizer for a longer text, such as an article. In this case, use the [text](../../../ui-elements/text.md) control with the property MaxLines.
- The control is designed to save vertical space, and only allows a limited number of lines, with a limited width (for example, [tiles](../../../ui-elements/tile.md) with 2 lines for the title).

### Do not use wrapping, truncation, or the combination of both techniques if:

- You want to show a standalone numeric value, such as 1,000.00 EUR. Use the [object number](../../../ui-elements/object-display-elements.md) with a formatter and a short or medium format instead.
- The text is inside another UI element that is not intended to wrap (such as a [button](../../../ui-elements/button.md)).

## Resources

Want to dive deeper? Follow the links below to find out more about related controls, the SAPUI5 implementation, and the visual design.

#### Elements and Controls

- [Text](../../../ui-elements/text.md) (guidelines)
- [Label](../../../ui-elements/label.md) (guidelines)
- [Object Display Components](../../../ui-elements/object-display-elements.md) (guidelines)
- [Link](../../../ui-elements/link.md) (guidelines)
