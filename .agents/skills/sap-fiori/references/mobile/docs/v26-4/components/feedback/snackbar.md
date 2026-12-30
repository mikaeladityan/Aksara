# Snackbar

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/feedback/snackbar) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/feedback/snackbar/usage)

Component: Snackbar

## Intro

A snackbar provides a brief message about the performance of a process at the bottom of the screen. It disappears without requiring the user’s dismissal.

*Snackbar (image omitted)* <!-- offline: ../../../media/snackbar-01-43397415.png -->

*Snackbar*

## Usage

**Do**

Use a snackbar to provide brief, non-intrusive feedback.

**Don't**

Don’t use a snackbar to convey important information.

**Top tips**

- Create text labels that are short and clear.
- Distinguish the action from the text label.
- Use the third line to display actions with longer text.
- Use different colors for the text label and the text button.
- Don’t use icons in snackbar.
- Avoid stacking snackbars on top of each other.

## Variations

### Snackbar with Text Label

The message on the snackbar directly relates to the process being performed, for example, files have been moved, item added to cart. The text label can have one or two lines of text.

*Snackbar containing a one-line message (top) and two lines message (bottom) (image omitted)* <!-- offline: ../../../media/snackbar-02-12a2257e.png -->

*Snackbar containing a one-line message (top) and two lines message (bottom)*

### Snackbar with Action

Snackbars can display a single text button that allows users to take action on a process performed by the app. To distinguish the action from the text label, the action text should be tinted.

*Snackbar with button (image omitted)* <!-- offline: ../../../media/snackbar-03-34da3a11.png -->

*Snackbar with button*

## Behavior and Interaction

A snackbar appears at the bottom of the screen and does not require the user’s dismissal. It appears momentarily and dismisses itself after 4-10 seconds.

### Consecutive Snackbars

When multiple app updates are necessary, snackbars should appear one at a time.

*Animation · User interaction with snackbar (image omitted)* <!-- offline: ../../../media/snackbar-04-62f0cf76.gif -->

*User interaction with snackbar*

## Resources

Development: [Snackbar](https://developer.android.com/reference/kotlin/androidx/compose/material3/package-summary#Snackbar%28androidx.compose.material3.SnackbarData,%20androidx.compose.ui.Modifier,%20kotlin.Boolean,%20androidx.compose.ui.graphics.Shape,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.graphics.Color%29), [Snackbar](https://github.com/material-components/material-components-android/blob/master/docs/components/Snackbar.md)

SAP Fiori for iOS: [Toast Message](https://www.sap.com/design-system/fiori-design-ios/components/feedback/toast-message)

Material Design: [Snackbars](https://material.io/components/snackbars#hierarchy-and-placement)

Related Components/Patterns: [Banner](banner.md), [Multi-Message Handling](multi-message-handling.md)
