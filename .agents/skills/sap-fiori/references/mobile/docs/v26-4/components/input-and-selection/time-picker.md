# Time Picker

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/time-picker) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/time-picker/usage)

Component: DatePicker, DatePickerDialog

## Intro

Time pickers can be used to select a time or duration.

*Intro 1 (image omitted)* <!-- offline: ../../../media/time-picker-01-1aab647b.png -->

*Time picker (left) and duration picker (right) in compact size*

## Usage

**Do**

Use a time picker for a time-related decision that the user needs to make.

**Don't**

- Don’t use a time picker for picking a number that isn’t related to time.
- Don’t use a time picker for selecting a date.

**Top tips**

- Customize the picker helper text to remind the user of the time being selected.
- Keep the helper text consistent with the form cell label if the picker was invoked using a form cell.
- Use the 12 or 24-hour format as needed for the time picker.

## Anatomy

### Time Picker

**A. Header**

Includes the selected time, helper text, and AM/PM selector.

**B. Clock**

Displays an analog clock that includes a clock hand that can be rotated to select an hour or minute.

**C. Footer**

Includes the “Keyboard” icon button and “Cancel” and “OK” label buttons.

*Time Picker 2 (image omitted)* <!-- offline: ../../../media/time-picker-02-f1cfb7eb.png -->

*Time picker anatomy*

### Duration Picker

**A. Header**
Includes a customizable title to remind users the duration being selected.

**B. Previous Value Preview**
Displays a preview of the previous value.

**C. Selected Value**
Displays the currently selected value.

**D. Next Value Preview**
Displays a preview of the next value.

**E. Footer**
Includes the “Cancel” and “OK” label buttons.

*Duration Picker 3 (image omitted)* <!-- offline: ../../../media/time-picker-03-29288270.png -->

*Duration picker anatomy*

**Information**

The duration picker is available in ViewBased only.

## Behavior and Interaction

### Time Picker

#### Time Selection

To select a value to update, users may tap on the hour or minute value. This changes the numbers displayed on the clock face to hours or minutes.

To select an hour or minute value, users may rotate the clock hand around the clock face. This updates the displayed digital time values. The default selected time is the current time.

The hour and minute values may also be updated using the keyboard.

*Time Selection 4 (image omitted)* <!-- offline: ../../../media/time-picker-04-764a7968.png -->

*Selecting a time in the time picker*

#### AM/PM Selection

Users may toggle between AM or PM using the AM/PM selector.

*AM/PM Selection 5 (image omitted)* <!-- offline: ../../../media/time-picker-05-2d00a5b1.png -->

*Switching from AM to PM in the time picker*

### Duration Picker

**Information**

The duration picker is available in ViewBased only.

#### Duration Selection

To select a duration, users may scroll through a list of values. The value in the horizontal center is the selected value.

*Duration Selection 6 (image omitted)* <!-- offline: ../../../media/time-picker-06-1dd36924.png -->

*Selecting a duration in the duration picker*

### Cancel and OK Selection

Tapping on the “Cancel” label button cancels any changes made to the time or duration selection and closes the picker dialog. Tapping on the “OK” label button saves any changes made to the time or duration selection and closes the picker dialog.

## Variations

### Input Mode

The time pickers include an input mode. This mode may be customized to be displayed as the default dialog when the picker is triggered. The user may switch to the picker selection mode by tapping on the “Clock” icon button in the dialog footer.

*Input Mode 7 (image omitted)* <!-- offline: ../../../media/time-picker-07-95599836.png -->

*Time input dialog*

## Adaptive Design

Time pickers adapt to different window sizes.

- For compact windows, the picker is shown in portrait mode.
- For medium and expanded windows, picker is shown in landscape.

*Adaptive Design 8 (image omitted)* <!-- offline: ../../../media/time-picker-08-dca0949b.png -->

*Time picker in landscape mode*

## Resources

Development: [DateTimePickerFormCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/date-time-formcell.html) (ViewBased), Time Pickers (Jetpack Compose), [DurationPickerFormCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/duration-formcell.html) (ViewBased)

SAP Fiori for iOS: [Pickers](https://www.sap.com/design-system/fiori-design-ios/components/input-and-selection/pickers)

Material Design: [Date Pickers](https://material.io/components/date-pickers#usage), [Time Pickers](https://material.io/components/time-pickers)

Related Components/Patterns: [Date & Time Picker Form Cell](time-picker-form-cell.md), [Dialogs](../system-components/dialogs.md), [Date Picker](date-picker.md)
