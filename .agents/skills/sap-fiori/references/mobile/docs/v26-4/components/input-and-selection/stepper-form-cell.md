# Stepper Form Cell

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/stepper-form-cell) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/stepper-form-cell/usage)

## Intro

A stepper form cell is a control that displays and allows users to incrementally increase or decrease a select value.

*Intro 1 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-01-c2680456.png -->

*Stepper form cell on compact screen (left) and expanded screen (right)*

## Usage

**Do**

Use the stepper form cell when a user needs to increase or decrease a value within a form where the value range is narrower.

**Don't**

Don’t use the stepper form cell when a user needs to input a continuous range of values or if the user’s workflow is nonlinear, where a form may not be as effective.

**Top tips**

- Ensure the stepper form cell label clearly represents the value, so the user understands what they are modifying.
- Ensure the defined increment to increase or decrease the value aligns with the use case.
  - The value increment, which determines how much it increases or decreases, can be customized beyond the default of one. Decimal values are supported, but negative increments are not allowed.
- Ensure accessibility labels are context-specific to give users a complete experience.

## Anatomy

**A. Label**

The label describes the intent or relationship to the stepper control.

**B. Helper Text (Optional)**

The helper text provides additional information about the stepper form cell to help give users more context.

**C. Stepper Container**

The stepper container holds the +/- buttons and the value input field.

**D. +/- Buttons**

The +/- buttons are interactive controls that provide users with the ability to incrementally adjust a value: the default increment is 1, and it can be configured for any whole or decimal amount.

**E. Value Input Field**

The value input field displays the current value and allows users to manually type in their desired value. The default starting value is configurable.

*Anatomy 2 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-02-74054d16.png -->

*Anatomy of a stepper form cell*

## Behavior and Interaction

### Tapping on the +/- Buttons

Tapping the '+' or '-' buttons incrementally adjusts the value. If the new value reaches the minimum or maximum limit, the corresponding button becomes disabled.

*Tapping on the +/- Buttons 3 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-03-dd4faef5.png -->

*Increasing the value by tapping the “+” button*

### Tapping on the Value Input Field

A user can tap the value input field to open the keyboard and enter an exact value. If the user types a value that exceeds the defined minimum or maximum value, an error message appears.

*Tapping on the Value Input Field 4 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-04-a3f615cf.png -->

*Invoking the keyboard by tapping the value input field*

## Variations

### Horizontal and Vertical Layouts

The stepper form cell can have a vertical or horizontal layout. We recommend using a consistent stepper form cell layout across the application.

*Horizontal and Vertical Layouts 5 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-05-31118d6d.png -->

*Stepper form cell horizontal layout (top) and vertical layout (bottom)*

## Adaptive Design

The stepper form cell is supported in compact, medium, and expanded device sizes. The stepper form cell can be configured to either stretch the full available container width or hug to contents.

*Adaptive Design 6 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-06-738e1343.png -->

*Stepper form cell container that expands the full width (left) and hugs to contents (right)*

## Accessibility

### Default Roles and Labels

The subcomponents of a stepper form cell include icon buttons assigned the button role and an input field assigned the edit box role. Screen readers should announce information based on these roles, using the labels indicated below.

**A. "-” Icon**

Role: Button

Label: “Decrease value by one”

**B. Value Input Field**

Role: Edit Box

Label: “# (Stepper current value)”

**C. "+” Icon**

Role: Button

Label: “Increase value by one”

*Default Roles and Labels 7 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-07-e172c386.png -->

*Stepper form cell SDK default roles and labels*

### Value Update Announcement

By default, an announcement confirms the value change immediately after the user performs the action.

If the button becomes disabled after the value changes, an additional announcement appears, stating "Reached minimum/maximum value" along with the corresponding icon.

*Value Update Announcement 8 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-08-31da0307.png -->

*Stepper form cell SDK default value update announcement*

### Label Customization

Default accessibility labels can be customized for each use case by editing the icon button's invisible labels. This provides context for users and improves wording for a more natural flow.

**A. "-” Icon**

Role: Button

Custom Label: “Remove one attendee”

**B. "+” Icon**

Role: Button

Custom Label: “Add one attendee”

**C. Value Update Announcement**

Role: Button

Custom Label: “Attendees set to two”

*Label Customization 9 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-09-a2d9431c.png -->
*Label Customization 10 (image omitted)* <!-- offline: ../../../media/stepper-form-cell-10-178d5492.png -->

*Stepper form cell custom roles and labels*

## Resources

Development: [Stepper](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/stepper.html)

SAP Fiori for iOS: [Stepper Form Cell](https://www.sap.com/design-system/fiori-design-ios/components/input-and-selection/stepper-form-cell)

SAP Fiori for Web: [Step Input](https://www.sap.com/design-system/fiori-design-web/ui-elements/step-input)
