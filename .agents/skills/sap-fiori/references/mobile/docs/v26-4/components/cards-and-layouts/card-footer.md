# Card Footer

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/cards-and-layouts/card-footer) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/cards-and-layouts/card-footer/usage)

Component: FioriMobileCard

## Intro

The card footer is the bottom part of a card that contains important or routine actions that directly impact the card, such as “Approve” or “Submit”. The footer can accommodate a maximum of two action buttons.

*Card with a highlighted card footer (image omitted)* <!-- offline: ../../../media/card-footer-01-f7f0a998.png -->

*Card with a highlighted card footer*

## Usage

**Do**

Use a card footer to integrate important user actions related to the content or functionality of the card.

**Don't**

Don't use a card footer for actions that are not directly related to the content or functionality of the card.

**Top tips**

- Include only one or two of the most important and routine actions in the card footer.
- If two buttons are used, always place the primary action on the right side of the footer.
- If two buttons are used, place the less important and secondary action on the left side of the footer.
- Ensure that the button’s wording reflects the action that will be performed after tapping on the button.
- Use short and concise button labels. If the button label needs to be very long, use icon buttons or only one button.
- Avoid using an overflow button in the card footer. Having overflow buttons in both the footer and header might lead to visual ambiguity, as they would look identical.

*Card footer with a maximum of two buttons (image omitted)* <!-- offline: ../../../media/card-footer-02-35bc4bce.png -->

*Card footer with a maximum of two buttons*

*Footer with an overflow button (image omitted)* <!-- offline: ../../../media/card-footer-03-622910e1.png -->

*Footer with an overflow button*

## Anatomy

**A. Card Footer Container**

The card footer container holds one button that is right-aligned by default or set to full width, or two buttons that are right-aligned within the card footer container.

**B. Primary Action Button**

The contained action button is used to highlight the most important action. Only use one primary action in a card. We recommend using the contained button style for actions that trigger or complete a task.

**C. Secondary Action Button**

The tonal action button is used for actions that are not the primary action. If the card doesn’t have a clear primary action or if the displayed actions are equally relevant, the card footer can include only tonal or text buttons. If the action is destructive, use the tonal negative style to warn users about taking extra precautions before performing an action.

*Card footer anatomy with one contained button (top left), one tonal button full width (top right), one contained and one tonal button (bottom left), and one tonal negative button and one contained button (bottom right) (image omitted)* <!-- offline: ../../../media/card-footer-04-8bbdd4f2.png -->

*Card footer anatomy with one contained button (top left), one tonal button full width (top right), one contained and one tonal button (bottom left), and one tonal negative button and one contained button (bottom right)*

**Information**

**Filled Buttons:** We recommend using filled buttons, such as contained or tonal buttons, for the main actions in a card. Filled buttons have a container with a solid fill. The filled style is visually more prominent than text buttons, which helps users identify the action they want to perform.

## Behavior and Interaction

Tapping on the button in the card footer performs the indicated action.

### User-Triggered Feedback Indicator

A user-triggered feedback indicator (progress indicator) refers to a visual element or cue on the card that provides feedback to the user as they perform the action. This indicator is triggered by the user’s actions and is designed to provide a response or confirmation. The overlay informs the user of the affected area that the content is not actionable during the process. Users can still navigate and take actions on other items that are not affected.

Depending on the use case, consider using a short, clear message (see [snackbar](../feedback/snackbar.md)) about the processes that have been performed to ensure that the user is informed.

*Overlay progress indicator on a card (image omitted)* <!-- offline: ../../../media/card-footer-05-51d2e2ac.png -->

*Overlay progress indicator on a card*

## Resources

Development: [Card System](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/mobile-cards.html#card-footer)

SAP Fiori for iOS: [Card Footer](https://www.sap.com/design-system/fiori-design-ios/components/cards-and-layouts/card-footer)

Related Components/Patterns: [Card Overview](cards-overview.md), [Card Header](card-header.md), [Card Body](card-body.md), [Button](../buttons/button.md)
