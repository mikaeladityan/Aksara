# Date and Time Pickers - Overview

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../../../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

Date and time pickers enable users to select, enter, and review dates and times. They support both structured input and interactive selection.

In the SAP Design System for Web, date and time selection is supported by a set of UI components:

- Calendar
- Time Picker
- Date Picker
- Date Range Selection
- Date/Time Picker

Each component supports a different level of detail and interaction. Use this overview to select the right component for the use case.

## Variants

### Calendar

A UI component for browsing and selecting dates.

- **Use when:** Users need to explore dates, select a single date, multiple dates, a full week, or a date range.
- **Behavior:** Displays days, months, or years in a grid. Supports navigation and selection.
- **Example:** Calendar showing November 4, 2025 as the current date.

Calendar

For complete guidance, see the [Calendar](../../../ui-elements/calendar.md).

### Time Picker

An input field combined with a clock popover for selecting time.

- **Use when:** Users need to select a time or a time range.
- **Behavior:** Supports typing a value in the input or selecting a time from the popover. Displays hours, minutes, and seconds.
- **Example:** Time picker with the popover open, showing 4:30 PM.

Time picker

For complete guidance, see the [Time Picker](../../../ui-elements/time-picker.md).

### Date Picker

An input field combined with a calendar popover for selecting a single date.

- **Use when:** Users need to enter or select one specific date.
- **Behavior:** Supports typing a date or selecting it from the calendar popover, which is collapsed by default.
- **Example:** Date picker showing November 4, 2025 as the current date.

Date picker

For complete guidance, see the [Date Picker](../../../ui-elements/date-picker.md).

### Date Range Selection

An input field combined with a calendar popover for selecting a date range.

- **Use when:** Users need to select a date range.
- **Behavior:** Supports entering or selecting a start and end date from the calendar popover; validates the range and closes the popover.
- **Example:** Date range selection showing November 17 to 21, 2025\.

Date range selection

For complete guidance, see the [Date Range Selection](../../../ui-elements/date-range-selection.md).

### Date/Time Picker

A UI component used to select both date and time.

- **Use when:** Users need to select both date and time in a single input field.
- **Behavior:** Supports selecting date and time in a single interaction by typing values or selecting them from the popover. Includes a footer with action buttons.
- **Example:** Date/time picker showing November 4, 2025 at 10:30 AM.

Date/time picker

For complete guidance, see the [Date/Time Picker](../../../ui-elements/datetime-picker.md).

## Component Usage Guidance

| Component | Use when... | Behavior | Example |
|---|---|---|---|
| **Calendar** | Exploring and selecting dates visually. | Displays navigation and selection of days, months, and years. | Selecting entire week. |
| **Time Picker** | Selecting or entering a specific time. | Supports typing in the input or selecting time from a clock popover. | Setting a meeting time. |
| **Date Picker** | Choosing a single date. | Supports typing a date in the input or selecting a date. | Entering a birth date. |
| **Date Range Selection** | Selecting a date range. | Supports selecting start and end date from the calendar or typing in the input. | Filtering data within a date range. |
| **Date/Time Picker** | Selecting both date and time in one interaction. | Supports date and time selection in a combined component. | Scheduling an appointment. |

For detailed design guidelines, see the individual pages for each component variant.

## Related Links

#### Guidelines

**Components**\
[Calendar](../../../ui-elements/calendar.md)\
[Date Picker](../../../ui-elements/date-picker.md)\
[Date/Time Picker](../../../ui-elements/datetime-picker.md)\
[Date Range Selection](../../../ui-elements/date-range-selection.md)\
[Time Picker](../../../ui-elements/time-picker.md)
