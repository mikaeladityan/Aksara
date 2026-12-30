# Date & Time Picker Form Cell

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/time-picker-form-cell) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/time-picker-form-cell/usage)

Component: Fiori: DateTimePickerFormCell, DurationPickerFormCell

## Intro

Picker form cells are used for making date and time-based selections.

*Intro 1 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-01-b0b0c2ef.png -->

*Time picker form cells in compact (left) and expanded layouts (right)*

## Usage

**Top tips**

Use an asterisk (\*) next to the list picker form cell label to indicate that the input is required. For broader or less experienced audiences, include a note such as “Fields marked with an asterisk are required” at the top or bottom of the page, and repeat this consistently across the app.

## Anatomy

### Single Value Picker Form Cell

Single value picker form cells are used for selecting a single value. They include the date, date range, time, and duration pickers.

**A. Label**

The label describes the topic or name of the picker. It may have an asterisk next to it to indicate that users need to select a value.

For broader or less experienced audiences, include a note such as “Fields marked with an asterisk are required” at the top or bottom of the page, and repeat this consistently across the app.

**B. Value**

The value shows the selected date, date range, time, or duration.

**C. Icon**

Unique icons are shown for the different picker form cell types. These icons help users understand what value can be picked.

**D. Helper Text**

The helper text provides additional information about the selection, such as hints, requirements, etc.

*Single Value Picker Form Cell 2 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-02-3635e9e6.png -->

*Single value picker form cell anatomy*

### Date and Time Picker Form Cell

Date and time picker form cells are used for selecting a date and time value.

**A. Label**

The label describes the topic or name of the picker. It may have an asterisk next to it to indicate that users need to select a value.

For broader or less experienced audiences, include a note such as “Fields marked with an asterisk are required” at the top or bottom of the page, and repeat this consistently across the app.

**B. Date Value**

The date value shows the selected date.

**C. Time Value**

The time value shows the selected time.

**D. Helper Text**

The helper text provides additional information about the selection, such as hints, requirements, etc.

*Date and Time Picker Form Cell 3 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-03-45b36313.png -->

*Date and time picker form cell anatomy*

## Behavior and Interaction

### Single Value Form Cell Selection

To select a value using a single value picker form cell, users may tap the form cell to open the associated dialog and update the value.

*Animation · Single Value Form Cell Selection 4 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-04-1c4a75ac.gif -->

*Updating the date of a date picker form cell*

### Date and Time Picker Form Cell Selection

To select a date using a date and time picker form cell, users may tap the selected date to open a date picker dialog and update the value. To select a time value, users may tap the selected time to open a time picker dialog and update the value.

*Animation · Date and Time Picker Form Cell Selection 5 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-05-c0562991.gif -->

*Updating the date and time of a date and time picker form cell*

### Validation Message

A validation message warns users when a picker form cell must contain a selection.
The validation message should be concise; we recommend no more than one line of text.

*Validation Message 6 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-06-8bc04ebe.png -->

*Date and time picker form cell with an error validation message*

## Variations

### Date Picker Form Cell

The date picker variant opens a date picker dialog, allowing users to make a single date selection.

*Date Picker Form Cell 7 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-07-e7b867ad.png -->

*Date picker form cell*

### Date Range Picker Form Cell

The date range picker variant opens a range picker full-page dialog, allowing users to make a date range selection.

*Date Range Picker Form Cell 8 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-08-b4e988f7.png -->

*Date range picker form cell*

### Time Picker Form Cell

The time picker variant opens a time picker dialog, allowing users to make a time selection.

*Time Picker Form Cell 9 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-09-26bbbbf9.png -->

*Time picker form cell*

### Date and Time Picker Form Cell

The date and time picker variant can open both a date and time picker dialog, allowing users to make both a date and time selection

*Date and Time Picker Form Cell 10 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-10-fba56f6c.png -->

*Date and time picker form cell*

### Duration Picker Form Cell

The duration picker variant opens a duration picker dialog, allowing users to make a duration selection.

*Duration Picker Form Cell 11 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-11-74bd7ca0.png -->

*Duration picker form cell*

**Information**

The duration picker form cell is available in ViewBased only.

## Adaptive Design

The picker form cells adapt to different screen sizes.

*Adaptive Design 12 (image omitted)* <!-- offline: ../../../media/time-picker-form-cell-12-af1bca53.png -->

*Date picker form cells in compact (top) and expanded (bottom) layouts*

## Resources

Development: [DateTimePickerFormCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/date-time-formcell.html), [DurationPickerFormCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/duration-formcell.html)

SAP Fiori for iOS: [Pickers](https://www.sap.com/design-system/fiori-design-ios/components/input-and-selection/pickers)

Material Design: [Date Pickers](https://m3.material.io/components/date-pickers/overview)

Related Components/Patterns: [Date Picker](date-picker.md), [Time Picker](time-picker.md)
