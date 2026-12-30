# Multi-Message Handling

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/feedback/multi-message-handling) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/feedback/multi-message-handling/usage)

## Intro

Multi-message handling helps users manage multiple messages within an app, making it easy for users to take action.

*Multi-message handling on compact screen (left) and expanded screen (right) (image omitted)* <!-- offline: ../../../media/multi-message-handling-01-9308ba0f.png -->

*Multi-message handling on compact screen (left) and expanded screen (right)*

## Anatomy

Multi-message handling follows the basic structure of a bottom sheet, prioritizing message components based on their importance. Error messages should appear first to capture the user’s attention.

**A. Banner**

The banner contains:

- Optional icon or image
- Message summary
- Button

**B. Bottom Sheet**

The bottom sheet displays message details.

**C. Title (Optional)**

The title includes a title text and action button for additional functions.

**D. Filter Feedback Bar (Optional)**

The filter feedback bar allows users to quickly filter messages.

**E. Section Header**

The section header includes a category title and action button for additional functions.

**F. Message Item**

The message item includes an icon or image, message content, and an optional action button to support user interactions.

*Multi-message handling anatomy (image omitted)* <!-- offline: ../../../media/multi-message-handling-02-c2b303f6.png -->

*Multi-message handling anatomy*

## Behavior and Interaction

### Trigger

The banner notifies the user of messages. Tapping the banner opens the multi–message handling bottom sheet for detailed viewing and interaction.

*Animation · Triggering multi-message handling from the banner (image omitted)* <!-- offline: ../../../media/multi-message-handling-03-4776962f.gif -->

*Triggering multi-message handling from the banner*

### Tap to Scroll

When the bottom sheet is open, tapping a message item automatically scrolls to the related field or section with the error, allowing users to address the issue.

*Animation · Tapping to auto-scroll allowing users to address the error (image omitted)* <!-- offline: ../../../media/multi-message-handling-04-b96333da.gif -->

*Tapping to auto-scroll allowing users to address the error*

### Clear

Tapping the “Clear All” button removes all messages displayed in the bottom sheet.

Tapping the “Clear” button in a section header removes only the messages within that specific section.

*Animation · “Clear” button in a section header that removes the messages specific to that section (image omitted)* <!-- offline: ../../../media/multi-message-handling-05-e1597bfc.gif -->

*“Clear” button in a section header that removes the messages specific to that section*

## Resources

SAP Fiori for iOS: [Multi-Message Handling](https://www.sap.com/design-system/fiori-design-ios/components/feedback/multi-message-handling)

Related Components/Patterns: [Banner,](banner.md) [Bottom Sheet](../system-components/bottom-sheet.md), [Header](../headers/header.md), [Filter Feedback Bar](../filter-feedback-bar.md), [Object Cell](../list-view-cells/object-cell.md)
