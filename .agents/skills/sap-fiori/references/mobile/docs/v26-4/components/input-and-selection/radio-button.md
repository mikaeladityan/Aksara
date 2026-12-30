# Radio Button Form Cell

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/radio-button) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/radio-button/usage)

Component: RadioButton

## Intro

Radio button form cells provide users with a set of mutually exclusive options. They allow them to select only one option from two or more choices. Each option is represented by a radio button.

## Usage

**Do**

Use radio button form cells:

- For single selection.
- When at least two distinct choices are available.
- To display all available options directly to users.

**Don't**

Don’t use radio button form cell:

- For multiple selection.
- If the options are numbers with fixed steps, use a [slider](sliders.md) instead.
- When there are only two mutually exclusive options, instead, use a single [checkbox](checkboxes.md) or [switch](switches.md). For example, to accept terms of use, use a single checkbox for “I agree” instead of two radio buttons for “I agree” and “I don’t agree”.

## Anatomy

##### A. Property Name

A set of radio buttons is used to show all available values for a certain property. The property name should be displayed at the top of the list. If the whole page is used to display available values, display the property name as the title in the app bar.

##### B. Radio Button Cell

A radio button followed by a text value forms one radio button cell. Each available option forms its own cell. Display the cells in a meaningful sequence, for example, in an alphabetical sequence for names.

##### C. Cell Group

Radio button cells can be grouped into categories. Each category has a header showing the name of the group.

*Anatomy of radio buttons (image omitted)* <!-- offline: ../../../media/radio-button-01-cc75a0b9.png -->

*Anatomy of radio buttons*

## Behavior and Interaction

The user taps a radio button cell to activate the related option. Each cell is one touch target. Tapping an activated option does not deactivate it but tapping a different option transfers activation to that option. Therefore, a user can select only one option from a group of radio button cells. When a specific option is disabled, apply 50% opacity to that radio button cell. Disabled options are not interactive.

*Enabled radio button cells (image omitted)* <!-- offline: ../../../media/radio-button-02-52ce6383.png -->

*Enabled radio button cells*

*Disabled radio button cells (image omitted)* <!-- offline: ../../../media/radio-button-03-5f9cc87e.png -->

*Disabled radio button cells*

## Resources

Development: [RadioButton](https://developer.android.com/reference/kotlin/androidx/compose/material3/package-summary#RadioButton%28kotlin.Boolean,%20kotlin.Function0,%20androidx.compose.ui.Modifier,%20kotlin.Boolean,%20androidx.compose.material3.RadioButtonColors,%20androidx.compose.foundation.interaction.MutableInteractionSource%29), [MaterialRadioButton](https://github.com/material-components/material-components-android/blob/master/docs/components/RadioButton.md)

Material Design: [Radio Buttons](https://material.io/components/radio-buttons)
