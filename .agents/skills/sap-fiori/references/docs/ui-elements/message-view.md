# Message View

You can use the message view to display messages that are not related to form or table fields.

## Intro

You can use the message view to display messages that are not related to form or table fields. These messages are triggered in response to a user action.

Although the message view can be embedded within various controls, we recommend that you use it only within a [dialog](dialog.md).

*Message view*

## Usage

### Use the message view if:

- You want to display multiple messages triggered by an action within a disruptive [dialog](dialog.md).

### Do not use the message view if:

- You want to display messages for form field validation. Instead, use the [message popover](message-popover.md).
- You want to display a single message that interrupts the user. Instead, use the [message box](message-box.md).

## Responsiveness

### Size S (Smartphone)

The responsiveness of the message view is determined by the [dialog](dialog.md#responsiveness) container in which it is embedded.

## Layout

### Filtering

#### Multiple Message Types – Filtering by Message Severity

If different types of messages are available, users can filter messages by type (error, warning, success, and information) using the segmented buttons at the top of the message view.

*Messages of different types can be filtered using the segmented buttons.*

#### One Message Type Only – Filtering Hidden

The filter bar is hidden if there is only one type of message (for example, only errors).

*The filter bar is hidden if all messages are of the same type.*

### List

*Message view list items*

The message view list includes the following:

1. **Short Description:** a simple and helpful short message text of up to 140 characters.
2. **Subtitle:** You can use the subtitle to give your message a description that helps users to identify the object they are looking for. It has a limit of 140 characters.
3. **Navigation to Message Details:** If message details are provided, the message view automatically provides a chevron on the right-hand side for navigating to the [message details](message-view.md#message-details). If the view contains only one message that also has message details, the message details page is displayed by default.
4. **Aggregating Messages:** You can aggregate messages by filling out the counter property of each list item. The message view only provides the counter property. The aggregation itself must be implemented by the app team.

### Message Details

*Message view \- Details*

The detail view includes the following:

1\. **Back-end short text**

2\. **Subtitle**

3\. **Back-end long text**

4\. **Optional link**

## Behavior and Interaction

#### Navigation to Message Details

If the backend contains a long text, the user can click the arrow/chevron on the right-hand side to view the full text in the message details.

*Navigation to message details*

#### Life Cycle

We recommend that messages no longer be displayed after the user closes the dialog (sap.m.MessageBox/sap.m.Dialog).

## Resources

#### Elements and Controls

- [Message Box](message-box.md) (guidelines)
- [Message Handling](../foundations/best-practices/global-patterns/messaging/messaging.md) (guidelines)
- [Message Popover](message-popover.md) (guidelines)
- [Dialog](dialog.md) (guidelines)
