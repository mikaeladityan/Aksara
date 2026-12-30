# Circular Progress Indicator

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/progress-indicators/circular-progress-indicator) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/progress-indicators/circular-progress-indicator/usage)

Component: FioriCircularProgressIndicator

## Intro

A circular progress indicator is a visual element that displays the status of ongoing processes, such as logging in, uploading files, or refreshing content in a circular shape. It typically consists of a circular track and a moving indicator that fills up the track as the progress increases.

*Content refresh with circular progress indicator (left) and partial loading with circular progress indicator (right) (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-01-b931dd3e.png -->

*Content refresh with circular progress indicator (left) and partial loading with circular progress indicator (right)*

## Usage

**Do**

- Use a circular progress indicator if the wait time exceeds one second.
- Use a circular progress indicator for the following scenarios:

  - User-triggered content refresh by pulling down or up.
  - Partial screen loading that requires blocking user interactions.
  - Full-screen processing, such as during payment checkout.

**Don't**

Don’t use a circular progress indicator for wait times under one second.

**Top tips**

- Use only one indicator type for each activity in an app, for example, if a circular indicator represents a refresh action on a screen, a linear indicator should not be used for the same action elsewhere in the app.
- Keep labels short – we recommend one line of text.
- For determinate indicators, include a progress value at the end of the label, for example, 60%, 30/100 etc.
- Use labels for error and success states.
- Don’t display a progress value for error/fail and success states.
- Avoid transitions from a circular to a linear progress indicator or vice versa.
- Don’t use labels when a loading process takes less than 10 seconds, or when the height or the width is too constrained.
- Try to avoid using progress indicators with two lines of text. Wrapping is not recommended and is only available for compact window sizes.

## Anatomy

### Active State

**A. Indicator**

**B. Track**

**C. Label (Optional**)

*Anatomy of determinate and indeterminate circular progress indicators in active state (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-02-c85c7a26.png -->

*Anatomy of determinate and indeterminate circular progress indicators in active state*

### Value State

**A. Indicator (Hidden by Track)**

**B. Track**

**C. Validation Message**

*Anatomy of circular progress indicators in error/fail (left) and success state (right) (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-03-1783ae38.png -->

*Anatomy of circular progress indicators in error/fail (left) and success state (right)*

## Behavior and Interaction

### Text Wrapping (Only for Mobile)

Labels are optional and should only be used when the process takes 10 seconds or more. They should be concise and, ideally, not exceed one line of text.

If the length of the text exceeds the available space, the text wraps into the next line and the progress indicator will keep its position on the top. Wrapping is not recommended and is only available for mobile window sizes ranging from 0-599 dp. Labels can’t exceed two lines of text.

*Text wrapping example of a circular progress indicator (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-04-12401605.png -->

*Text wrapping example of a circular progress indicator*

### Value States

#### Error/Fail State

If an error occurs or a process fails, the loading animation stops. The indicator turns red and the entire track fills with the error color.

Labels are mandatory and should always inform the user what kind of error/fail happened and how this issue can be resolved. The message should be as concise as possible. Follow the guideline for indicators with a label.

*Animation · Error/fail state behavior of a circular progress indicator (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-05-ec320c50.gif -->

*Error/fail state behavior of a circular progress indicator*

#### Success State

The success state is triggered after the successful completion of a process or request. The indicator turns red and the entire track fills with the success color.

Depending on the use case, you can choose one of the following options for the success indicator

- Persisting until the user triggers another action, such as closing or changing screens
- Disappearing after 3 seconds

Labels are mandatory for the success message and should be concise. A short information about the completed process or the executed action is sufficient, for example, “Download completed”. One line of text is recommended.

*Animation · Success state behavior of a circular progress indicator (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-06-9ef3a18d.gif -->

*Success state behavior of a circular progress indicator*

### Swipe to Refresh

The circular loading indicator appears at the top of the existing content when the user triggers the content refresh by swiping down the page. This action loads new data from the server and displays it in the interface. The indicator disappears once the loading process is complete, or when the user navigates away from the content that is being refreshed.

The swipe-to-refresh behavior should be used with dynamic content sorted in descending order. In these cases, the most recent content always appears on top. Common examples are inboxes sorted by descending date, or other types of lists and card collections.

*Animation · Swipe-down behavior of the circular progress indicator (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-07-14afbd0e.gif -->

*Swipe-down behavior of the circular progress indicator*

### Scroll Up to Load

The circular loading indicator appears at the bottom of the existing content when a user scrolls beyond the end of the data that the application has loaded in memory. The indicator disappears when the loading process is complete, or when the user navigates away from the content that is being refreshed.

*Animation · Scroll-up behavior of the circular progress indicator (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-08-3ca2b3d3.gif -->

*Scroll-up behavior of the circular progress indicator*

## Variations

Circular progress indicators display progress by animating an indicator along an invisible circular track in a clockwise direction. They can be applied directly to a surface or a card.

### Regular Use Case

**A. Determinate Circular Progress Indicator**

The determinate circular progress indicator moves from 0 to 360 degrees along an invisible circular track and fills it with color. This variation is used when the process completion can be determined.

*Animation · Determinate circular progress indicator (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-09-78e85be2.gif -->

*Determinate circular progress indicator*

**B. Indeterminate Circular Progress Indicator**

Indeterminate circular progress indicators grow and shrink in size as they move along an invisible track. They should be used when the process completion can’t be determined, or when it is not necessary to indicate how long an activity will take.

*Animation · Indeterminate circular progress indicator (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-10-d2da95bb.gif -->

*Indeterminate circular progress indicator*

**C. Indeterminate to Determinate Circular Progress Indicator**

The indicator can switch from an indeterminate state to a determinate state. It should be used when an indeterminate process reaches a point where its duration can be determined and the loading animation can be stopped.

*Animation · Circular progress indicator (indeterminate to determinate) (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-11-31ff884b.gif -->

*Circular progress indicator (indeterminate to determinate)*

**C. Circular Progress Indicator with Label**

- Labels are optional to communicate the status and progress. If there is nothing to communicate, then having no label is valid.
- Only include labels to give extra context or to provide useful information. For example, what information the progress bar is processing. Avoid using terms such as “loading” that don’t add any value.
- Use sentence style capitalization.
- We recommend including a progress value, for example, 60%, 30/100, etc., at the end of the label for determinate indicators to show how much of the process is already completed, the current progress, and how much is remaining.
- The display of the progress value is under application control. The application should be able to turn the progress value off.
- Keep labels short – we recommend one line of text.

*Animation · Circular progress indicator with label (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-12-3d8ee30f.gif -->

*Circular progress indicator with label*

### Checkout Use Case

Checkout use cases are processing states triggered by user actions. During a checkout process, any user action on the affected content is not encouraged; it may interrupt the process. Use only the indeterminate variant in these cases. A checkout use case can be one of the following types:

**A. Same-Screen Loading**

A circular progress indicator can be used when a screen is in progress to transition to a new screen, triggered by a user action. The circular progress indicator is placed in a message box on top of a dialog overlay. The message is used to briefly inform users about the progress. The dialog overlay and the message disappear once the loading is complete.

If needed, use a banner or a snackbar to inform users about an error state.

*Same-screen loading example with a circular progress indicator in a message box (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-13-913c2e1c.png -->

*Same-screen loading example with a circular progress indicator in a message box*

**B. Partial Loading**

A circular progress indicator can be used when a part of the screen content needs to be loaded or refreshed. The circular progress indicator is placed on the top of an overlay that covers the content. The progress indicator and the overlay disappear once the loading is complete. No message is needed for a partial loading use case.

If needed, use a banner or a snackbar to inform users about an error state.

*Partial loading example with a circular progress indicator on top of a card (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-14-bdf887ec.png -->

*Partial loading example with a circular progress indicator on top of a card*

### In-Place Loading Use Case

In-place loading scenarios occur when loading is initiated by a button. An indicator within the button shows the loading state.

We recommend using an indeterminate indicator inside a loading button, but only if the loading process takes a few seconds. If the loading time is too short or too long, opt for a regular circular progress indicator instead. Once loading is complete, the button reverts back to its original state or changes to a different icon button.

*Animation · In-Place Loading Use Case 15 (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-15-dcf7b6bf.gif -->

*Loading in an object cell*

To display the exact progress, it’s best to use a linear progress indicator. You can also change the button to a disabled state if required. Once loading is completed, the button either transforms into a new button or changes back to its original state.

*Animation · In-Place Loading Use Case 16 (image omitted)* <!-- offline: ../../../media/circular-progress-indicator-16-e0732d53.gif -->

*Loading in an object cell with a linear progress indicator*

When using the TalkBack feature, any changes to a button's state should be announced while it's focused. If loading fails, notify the user with a snackbar. If the icon button transforms into a different icon button after loading, TalkBack should announce the new button's function and, if necessary, provide context about the function, for example, downloading selected file.

## Resources

Development: [FioriCircularProgressIndicator,](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/circularprogressindicator.html) [CircularProgressBar](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/circular-progress-bar-view.html)

SAP Fiori for iOS: [Feedback Indicators](https://www.sap.com/design-system/fiori-design-ios/components/feedback/feedback)

Material Design: [Progress Indicator](https://material.io/components/progress-indicators)

Related Components/Patterns: [Loading State Button](../buttons/button.md#loading-state-button)
