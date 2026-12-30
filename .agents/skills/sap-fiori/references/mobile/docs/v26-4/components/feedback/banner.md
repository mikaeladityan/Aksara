# Banner

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/feedback/banner) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/feedback/banner/usage)

Component: Fiori: Banner

## Intro

A banner is a notification that appears at the top of the screen to inform users about internet connectivity, errors, or synchronization statuses. It allows users to take a recommended action or to ignore the notification. Banners remain on screen until dismissed by the user, or if the state that caused the banner is resolved.

*Banner on mobile (left) and on tablet (right) (image omitted)* <!-- offline: ../../../media/banner-01-9de57fce.png -->

*Banner on compact screen (left) and expanded screen (right)*

## Usage

**Do**

Use a banner when the user needs to be informed about a certain event or a change in system status.

**Don't**

Don’t use a banner to show component level messages.

**Top tips**

- Keep the text of the notification message short and concise to avoid blocking other important content on the screen.
- Only show one banner at a time.
- Only add up to two actions on a banner.
- Banners should be displayed at the top of the screen, below a top app bar.

## Anatomy

**A. Icon or Image (Optional)**

**B. Text**

The banner text can be one to three lines on compact and one or two lines on regular.

**C. Buttons**

A banner can provide up to two actions, which can be displayed as text buttons only.

*Banner anatomy (image omitted)* <!-- offline: ../../../media/banner-02-dc4e1b99.png -->

*Banner anatomy*

## Behavior and Interaction

Banners typically appear when a screen loads content and remain on screen until dismissed by the user.

*Animation · Banner appearing and dismissing (image omitted)* <!-- offline: ../../../media/banner-03-a63197ff.gif -->

*Banner appearing and dismissing*

*Animation · Banner behavior with scrolling content (image omitted)* <!-- offline: ../../../media/banner-04-8c6028c0.gif -->

*Banner behavior with scrolling content*

## Variations

### One-Line Text Banner

A. One-line text with one action

B. Icon or image and one-line text with two actions

C. One-line text with two actions

D. Error state one-line text

E. Error state one-line text with action

*Banner with one-line text (image omitted)* <!-- offline: ../../../media/banner-05-bed4b0ac.png -->

*Banner with one-line text*

### Two-Line Text Banner

A. Two-line text with two actions

B. Icon or image and two-line text with two actions

C. Error state two-line text with action

*Banner with two-line text (image omitted)* <!-- offline: ../../../media/banner-06-b0a8c90e.png -->

*Banner with two-line text*

### Three-Line Text Banner

Three-line text with two actions (only for compact devices)

*Banner with three-line text (mobile only) (image omitted)* <!-- offline: ../../../media/banner-07-aa9c70ad.png -->

*Banner with three-line text (for compact devices only)*

### Banner with Other Value Status

A. Three-line text with action

B. Other value status by using different semantic colors

*Banner with Other Value Status 8 (image omitted)* <!-- offline: ../../../media/banner-08-ebe8a16e.png -->

*Banner with other value status*

**Information**

When there are different types of messages, the banner message with the highest priority is displayed first. For example, if there are both errors and warnings, the error state banner text with the corresponding error state color is displayed at the top.

## Resources

Development: [Banner Messages,](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/banner.html) [Fiori Banner](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/banner.html)

SAP Fiori for iOS: [Banner](https://www.sap.com/design-system/fiori-design-ios/components/feedback/banner)

Related Components/Patterns: [Multi-Message Handling](multi-message-handling.md)
