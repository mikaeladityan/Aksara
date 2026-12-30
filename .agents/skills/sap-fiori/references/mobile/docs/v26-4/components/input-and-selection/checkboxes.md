# Checkbox Form Cell

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/checkboxes) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/checkboxes/usage)

Component: CheckBox

## Intro

A checkbox form cell lets users set a binary value on the option associated with the control. When they tap the checkbox, it toggles between checked and unchecked. Checked means that the state described by the checkbox text applies, or that the item has been chosen. Within a group of checkboxes, each checkbox can be checked or unchecked. This allows users to select multiple options from one group.

## Usage

**Do**

Use checkbox form cells:

- For multi-select. Each option in the group can be selected independently of each other
- When only one option can be selected or deselected, for example, to accept terms of use. Use it only if the meaning is obvious (single checkbox).
- To display all available options directly to users.

**Don't**

Don’t use checkbox form cells:

- For single selection. Use [radio buttons](radio-button.md) instead.
- If you want to offer two options for a “yes/no” or “on/off” type of decision. Use a [switch](switches.md) control instead.

## Anatomy

**A. Property Name**

A set of checkboxes is used to show all available values for a certain property. The property name should be displayed at the top. If the whole page is used to display available values, display the property name as the title in the app bar.

**B. Checkbox Cell**

A checkbox followed by a text value forms one checkbox cell. Each available option has its own cell. Display the checkbox cells in a meaningful sequence, for example, alphabetical sequence for names.

**C. Cell Group**

Checkbox cells can be grouped into categories. Each category has a [header](../headers/header.md) showing the name of the group.

*Anatomy of checkboxes (image omitted)* <!-- offline: ../../../media/checkboxes-01-f6214818.png -->

*Anatomy of checkbox form cells*

## Behavior and Interaction

The user taps a checkbox to toggle the state of the checkbox between checked and unchecked. Each checkbox cell is one touch target. When a specific option is disabled, apply 50% opacity to that checkbox cell. Disabled options are not interactive.

*Enabled checkbox cells (image omitted)* <!-- offline: ../../../media/checkboxes-02-5e90093b.png -->

*Enabled checkbox cells*

*Disabled checkbox cells (image omitted)* <!-- offline: ../../../media/checkboxes-03-4776316a.jpg -->

*Disabled checkbox cells*

## Resources

Development: [CheckBox](https://developer.android.com/reference/kotlin/androidx/compose/material3/package-summary#Checkbox%28kotlin.Boolean,%20kotlin.Function1,%20androidx.compose.ui.Modifier,%20kotlin.Boolean,%20androidx.compose.material3.CheckboxColors,%20androidx.compose.foundation.interaction.MutableInteractionSource%29), [MaterialCheckBox](https://github.com/material-components/material-components-android/blob/master/docs/components/Checkbox.md)

Material Design: [Checkboxes](https://material.io/components/checkboxes#usage)
