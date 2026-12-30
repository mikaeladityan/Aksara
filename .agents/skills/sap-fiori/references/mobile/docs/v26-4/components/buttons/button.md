# Buttons

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/buttons/button) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/buttons/button/usage)

Component: FioriTonalButton, FioriFilledButton, FioriTextButton, FioriFilledIconButton, FioriTonalIconButton, FioriStandardIconButton

## Intro

Buttons allow users to perform actions, make decisions, or begin a process. The label of a button communicates the action that it is going to initiate.

*Examples of different buttons (image omitted)* <!-- offline: ../../../media/button-01-f317c268.png -->

*Examples of different buttons*

## Usage

Buttons should only be used for actions. Avoid using too many buttons – if users have too many options, it is difficult for them to decide. If you want the user to select one option from a small group or to provide access to specific categories, offer a segmented control instead of a button.

**Do**

Use buttons for actions only.

**Don't**

Don’t use buttons if you want users to choose one option from a small selection or to navigate to specific categories; consider using a segmented control instead.

**Top tips**

- Buttons should be easy to find within the UI.
- Use simple and concise wording to describe a button’s action.
- Use a button type in accordance with its visual hierarchy
- Do not wrap text inside a button, as a text label should remain on a single line.
- Do not stack buttons above each other. Place them side by side.
- Avoid using too many buttons.

## Anatomy

**A. Icon (Optional)**

The Icon is a visual glyph that supplements text in instances where additional context is needed.

**B. Label**

The label is the textual content that describes the button’s action to the user.

**C. Container**

The container is a rectangular shape that wraps the button’s contents.

*Anatomy of a button (image omitted)* <!-- offline: ../../../media/button-02-1ce60780.png -->

*Anatomy of a button*

## Behavior and Interaction

### Button States

Buttons have several states that provide visual feedback on a button’s interaction.

**A. Enabled State**

Communicates a button’s default state.

**B. Hover State**

Indicates that the button is a hover target when the cursor is over the button.

**C. Focus State**

Indicates that the button is focused when navigating with a keyboard.

**D. Pressed State**

Communicates that the button has been pressed.

**E. Disabled State**

Discloses that the button has been disabled.

*Button states from left to right: enabled (A), hover (B), focus (C), pressed (D), disabled (E) (image omitted)* <!-- offline: ../../../media/button-03-6b63682d.png -->

*Button states from left to right: enabled (A), hover (B), focus (C), pressed (D), disabled (E)*

## Variations

### Button Types

#### Simple Button

There are three different variations of buttons that provide different levels of visual hierarchy. The following are three button variations:

**A. Contained**

**B. Tonal**

**C. Text**

*Example showing contained (A), tonal (B), and text (C) button variations (image omitted)* <!-- offline: ../../../media/button-04-b9145a28.png -->

*Example showing contained (A), tonal (B), and text (C) button variations*

#### Contained Button

Contained buttons have a saturated background color making them the buttons with the highest prominence. Use contained buttons for the most important actions in a user’s workflow.

*Contained button in the persistent footer (image omitted)* <!-- offline: ../../../media/button-05-1f78206b.png -->

*Contained button in the persistent footer*

#### Tonal Button

Tonal buttons are used to add more emphasis than text buttons without the visual prominence of a contained button. Use tonal buttons to represent actions that are significant in a user’s workflow.

*Tonal buttons used in a card and table preview (image omitted)* <!-- offline: ../../../media/button-06-61d336d6.png -->

*Tonal buttons used in a card and table preview*

#### Text Button

Text buttons are used for less important actions in the UI. Use text buttons for secondary actions that supplement a user’s workflow.

*Text button used in a section footer (image omitted)* <!-- offline: ../../../media/button-07-1c32673f.png -->

*Text button used in a section footer*

#### Loading State Button

The loading state can be applied to a button when a user-triggered non-disruptive progress is being processed. The original icon and/or text is replaced with an activity indicator and/or loading message. The color and style of a loading state button follows that of a tap state button. A label is optional for loading state buttons, especially for buttons in a container with limited space.

*From top to bottom: contained loading state button, tonal loading state button, text and icon loading state button (image omitted)* <!-- offline: ../../../media/button-08-5121feef.png -->

*From top to bottom: contained loading state button, tonal loading state button, text and icon loading state button*

##### Loading State Button Size Variants

**Auto-Width Loading Button**: When there is only one button in a container, the button width may change according to the text length to show the full loading message.

*Auto-width loading button (image omitted)* <!-- offline: ../../../media/button-09-7f715b06.png -->

*Auto-width loading button*

**Fixed-Width Loading Button**: When there is one or multiple buttons in a container, the button width may stay fixed to the default state width. It can hide the text-loading message and only show the activity indicator when there is not enough space. Changing other buttons to disabled state during the progress is recommended.

*Fixed-width loading button (image omitted)* <!-- offline: ../../../media/button-10-2b869a46.png -->

*Fixed-width loading button*

**Full-Width Loading Button**: When there is one or multiple buttons in a container, the button width may change to the full width of the container to show the full loading message. Other buttons the user didn’t act on will be hidden until the loading process is finished.

*Full-width loading button (image omitted)* <!-- offline: ../../../media/button-11-7775495c.png -->

*Full-width loading button*

##### Loading State Button States

- **Processing State**: In the processing state, the activity indicator replaces the original icon and/or label and keeps rotating until the process is complete. Apply the animation when the processing time is longer than 1s.
- **Success State**: When the processing succeeds, the indicator can be replaced with a success icon, and the text is replaced with a success message. The button can be disabled if necessary.
- **Fail State**: if the loading fails, the button will go back to the original button.

*Success state loading button (image omitted)* <!-- offline: ../../../media/button-12-3c3ed58c.png -->

*Success state loading button*

*Fail state loading button (image omitted)* <!-- offline: ../../../media/button-13-d426ca8e.png -->

*Fail state loading button*

### Button Sizes

Buttons are by default dynamic in width and are dependent on the container they are placed in, but they can also be set to a fixed width and height. The touch area of a button should not be less than 48dp.

**A. Auto-Width Buttons**

The button container of an auto-width button grows automatically to fit the size of the text. Auto-width buttons have by default a fixed height of 48dp. We recommend using auto-width buttons within components, for example, within the object cell.

**B. Standalone Buttons**

We recommend buttons with a fixed width of 201pt and 48dp height for standalone pages, such as onboarding or sign-in screens.

**C. Full-Width Buttons**

For vertical button stacks we recommend using full-width buttons which lead to a padding of 16pt on the left and right side of the button. Per default, full-width buttons have a width of 343pt and a height of 48dp

*Auto-width button (A), standalone button (B), and full-width button (C) (image omitted)* <!-- offline: ../../../media/button-14-b9b64461.png -->

*Auto-width button (A), standalone button (B), and full-width button (C)*

### Button Styles

Button styles play alongside the button types to add another layer of complexity to the UI. The following are the Horizon button styles:

**A. Tint**

**B. Neutral**

**C. Negative (Semantic)**

*Tint (A), neutral (B), and negative buttons (C) (image omitted)* <!-- offline: ../../../media/button-15-caa37417.png -->

*Tint (A), neutral (B), and negative buttons (C)*

#### A. Tint

The tint button style can emphasize available actions and encourage users to interact with them. The primary button’s default style is not different from the tint one.

- **Usage Contained**: Use contained tint for primary actions. Only one action on the screen should be styled in the primary style.
- **Usage Tonal**: Use tonal tint if there are several actions with the same importance. If it is used in combination with negative actions, it can be used for positive actions.
- **Usage Text**: Use the text tint style if the action is placed within the navigation bar or if it has the lowest priority compared to other actions on the screen.

#### B. Neutral

The neutral button style reflects an intermediate level of visual hierarchy. The neutral button style can be used for actions that have a medium priority.

- **Usage Tonal**: Use tonal neutral style if you have multiple buttons within a view and want to visually highlight the priority of the different actions. Tint style always reflects a higher importance than neutral style. The usage depends on the context of the app and needs to be decided on app level.
- **Usage Text**: Use text neutral for actions with a low importance. However, the usage depends on the context of the app and needs to be decided on app level.

#### C. Semantic (Negative)

The negative button style indicates destructive actions and warns users to take extra precautions when interacting with the buttons.

- **Usage Tonal**: Use tonal negative if there are several actions with the same importance and one or more of them are negative, app designers can style the negative button in the tonal negative style.
- **Usage Text**: Use text negative style if there are several negative actions within the page, for example, within several object cells, or if the negative button has the lowest importance.

*Button examples for a positive, negative, and neutral action (image omitted)* <!-- offline: ../../../media/button-16-2991290b.png -->

*Button examples for a positive, negative, and neutral action*

## Resources

Development: [FioriTonalButton](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/button.html#tonal-button), [FioriFilledButton](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/button.html#filled-button), [FioriTextButton](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/button.html#text-button), [FioriFilledIconButton](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/button.html#filled-icon-button), [FioriTonalIconButton](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/button.html#tonal-icon-button), [FioriStandardIconButton](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/button.html#standard-icon-button), [MaterialButton](https://github.com/material-components/material-components-android/blob/master/docs/components/Button.md)

SAP Fiori for iOS: [Buttons](https://www.sap.com/design-system/fiori-design-ios/components/buttons)

SAP Fiori for Web: [Button](https://www.sap.com/design-system/fiori-design-web/ui-elements/button-web-component)

Material Design: [Buttons](https://m3.material.io/components/buttons/overview)

Related Components/Patterns: [Footer](../navigation-and-search/footer.md)
