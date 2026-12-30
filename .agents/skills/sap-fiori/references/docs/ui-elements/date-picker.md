# Date Picker

The date picker lets users select a localized date using touch, mouse, or keyboard input. It consists of two parts: the date input field and the date picker.

This guideline now covers both SAPUI5 and SAP Web Components. [Learn more](../discover/get-started/ui-elements-sap-design-system.md#transition-to-unified-component-guidelines).

## Intro

The date picker is a UI component used to select a single date using touch, mouse, or keyboard input. It supports manual entry in the input field and calendar-based selection via the date picker button.

*Image: Date picker showing Nov 4, 2025 in the input field and a calendar icon on the right.*

Date picker

### Component availability

This component is available in the following libraries:

| Library | Technical Name | Identifier |
|---|---|---|
| SAPUI5 Demo Kit | sap.m.DatePicker | :badge, info, large, _, SAPUI5: |
| SAP Web Components | ui5-date-picker | :badge, info, large, _, SAP Web Components: |
| SAP Fiori for Web UI Kit (Figma) | Date Picker | :badge, info, large, _, Figma: |

## When to Use

**Do**

Use the date picker to:

- Let users select a single date.
- Let users navigate directly from one month or year to another.

**Don't**

Don’t use the date picker to:

- Provide a combined date and time input component. In this case, use the [date/time picker](datetime-picker.md).
- Keep the calendar visible and prominent or offer multiple days selection. Use the [calendar](calendar.md) instead.
- Enter a date range. Use the [date range selection](date-range-selection.md) instead.

**Top tip:**

- Support direct date entry by typing the value in the input field.
- Choose the appropriate date picker type (date, month, or year) depending on the required level of granularity.
- Use value-state messages to provide meaningful and actionable feedback.
- Define minimum and maximum dates when business rules apply to prevent invalid input at the source.
- Use placeholders to clearly indicate the expected date format.
- Use an icon button, text button, or a link to trigger the opening of the popover when you need to hide the input field.
- Provide tooltips on the date picker button and the calendar to improve clarity and usability.
- Offer a “current date” shortcut to help users return quickly to the present moment.
- Enable special dates with a legend to highlight important days, such as holidays or events.
- Add a footer with *OK* and *Cancel* buttons when you need users to explicitly confirm the date selection.
- Use mixed calendar views only when users need to compare or work across different calendar systems.
- Apply the appropriate content density (compact or cozy) based on device size and interaction mode.

## Anatomy

A date picker consists of the following elements:

1. **Date picker input field:** The container in which a user enters data.
2. **Date picker button:** The button that opens the date picker popover.
3. **Date picker popover:** The popover that contains the calendar.

Note: For more detailed explanation of what the calendar container contains, refer to the [calendar](calendar.md).

*Image: Date picker anatomy with an input field with calendar icon and an open calendar popover with month navigation arrows, weekday headers, and selectable dates.*

Date picker anatomy

## Types

The date picker supports several configuration modes that control the level of selection. Each mode defines whether the component functions as a date, month, or year picker.

### Basic date picker

The basic date picker allows users to enter a date by either typing it in the input field or selecting it from the calendar.

*Image: Basic date picker with an input field and open calendar popover below it for November 2025 with November 4 as the current and selected date.*

Basic date picker

### Month picker

This type supports selecting a specific month. The calendar opens in month view, where only months can be selected. Users can also type a month directly in the input field.

Note: Day selection is not supported in this mode.

*Image: Date picker in month picker view showing all months of 2025 with November selected.*

Date picker in month picker view

### Year picker

This type allows users to pick a specific year. The calendar opens in year view, where only years can be selected. Users can also type in the input field to enter the desired year.

Note: Day and month selections are not available in this mode. Year ranges are part of the year view and cannot be selected independently.

*Image: Date picker in year picker view showing years 2013 through 2032 with 2025 selected.*

Date picker in year picker view

### Mixed calendar

The mixed calendar displays a combination of two different calendars into one calendar view. One of the calendars is defined as primary and the other one as secondary.

Note: Do not display week numbers for this type of calendar.

*Image: Date picker showing a mixed calendar view with primary and secondary calendar systems displayed together.*

Date picker with mixed calendar

## States

The date picker component supports different states to reflect its current interaction and validation status. Each state indicates whether the component is available for interaction and whether the entered value is valid or requires attention.

### Component states

**A. Enabled:** Supports manual date entry in the input field and calendar-based selection via the date picker button.

**B. Disabled:** The component is visible but not interactive.

**C. Read-only:** Displays a value that cannot be edited. Supports focus for copying only.

*Image: Three date pickers in enabled, disabled, and read-only states showing Nov 4, 2025\.*

Date picker component states

For more information, see [Component States](../foundations/interaction/states/interaction-foundations-component-states.md).

### Interaction states

The date picker supports the following interaction states, which indicate the current interaction status of the input field and the date picker button:

**A. Regular:** Displays the default interaction state of the input field and the date picker button.

**B. Hover on input:** Displays the hover state when the cursor is over the input field.

**C. Hover on button:** Displays the hover state when the cursor is over the date picker button.

**D. Active:** Displays the focused state of the input field ready for user input.

**E. Active button state:** Displays the pressed state of the date picker button while the calendar is open.

*Image: Five date pickers showing regular, hover on input, hover on button, active, and active button states showing e.g. Dec 31, 2025\.*

Date picker interaction states

For more information, see [Interaction States](../foundations/interaction/states/interaction-foundations-interaction-states.md).

### Value states

The date picker input supports four value states to indicate different validation or informational statuses:

**A. Negative:** Indicates an invalid date value.

**B. Critical:** Indicates a date value that requires attention.

**C. Positive:** Confirms a valid date value.

**D. Information:** Signals neutral status or context without implying errors or warnings.

*Image: Four date pickers showing negative, critical, positive, and information value states.*

Date picker value states

For more information, see [How to Use Semantic Colors](../foundations/best-practices/ui-elements/how-to-use-semantic-colors.md).

### Value states with value state messages

When users select a date, the component displays a value state message in the input field indicating whether the entered date is valid or requires attention. This message also appears in the popover when it is open.

Note: The positive state does not display a value state message.

*Image: Date pickers showing value state messages in negative, critical, and information states, both in the input field and calendar popover.*

Date picker with value state messages

For more information, see [Value States](../foundations/interaction/states/interaction-foundations-value-states.md).

### Focus state

The focus state indicates which element is currently focused.

**A. Unfocused:** Applies to elements that are not focused.

**B. Focused:** Displays a visible focus highlight around the input field or the selected calendar element (date, month, year, and the previous/next buttons).

*Image: Date pickers showing unfocused and focused states in the input field and calendar.*

Date picker focus state

For more information, see [Focus States](../foundations/interaction/states/interaction-foundations-focus-states.md).

### Selection state

The selection state indicates whether an element is selected.

**A. Unselected:** Displays the default, unselected state.

**B. Selected:** Displays the selected state with visual distinction.

*Image: Date picker showing unselected and selected date states within the calendar.*

Date picker selection state

For more information, see [Selection States](../foundations/interaction/states/interaction-foundations-selection-states.md).

## Behavior and Interaction

Users can set the date in two ways:

- By typing in the input field.
- By choosing a date from the calendar. After selection, the calendar closes and the date appears in the date input field.

### Input field entry

When the user types a valid date in the input field, the calendar updates to reflect the entered date.

**A. Regular:** Displays the input field with placeholder text.

**B. Input active:** Displays the focused input field.

**C. Date entered:** Displays the entered date.

To confirm the entry, the user presses **Enter** or clicks outside the input field. If the value is valid, the date is applied; otherwise, a value state message appears.

*Image: Three date pickers showing placeholder text 'Enter date', an active input field with the caret at the beginning of the field, and an entered date of Nov 23, 2025\.*

Date picker input entry

### Date selection

Clicking the date picker button (A) opens the calendar (B), allowing users to select a date. Once a date is selected, the value is updated in the input field, and the calendar closes automatically (C).

The calendar previous/next buttons navigate between month and year views. Selecting the current month switches the calendar to the month view, where users can choose a different month. After a month is selected, the calendar returns to the day view.

The same interaction pattern applies when selecting a year: choosing a year switches back to the day view.

Note: The user can decide not to select a date after opening the calendar. Clicking outside of the component closes the calendar and no selection is made.

*Image: Three date pickers showing the date picker button in focus (A), an open calendar popover with Nov 11 selected (B), and the selected date of Nov 11, 2025 displayed in the input field (C).*

Date picker date selection

### Opening the date picker by another component :badge, info, large, \_, SAPUI5 Only:

The date picker can be opened by a separate component, such as a button, an icon button, or a link, which acts as the trigger for the calendar popup. The opening component should include clear visible text or a tooltip describing the action (for example, “Open Date Picker”).

*Image: Text link labeled 'Open Date Picker', followed by a text button labeled 'Open Date Picker' below it, and an icon button above an open date picker calendar with Nov 11, 2025 selected.*

Date picker opened by another component

### Tooltip

The date picker supports tooltips at two levels:

- Input field (optional)
- Date picker button.

Note: For detailed guidance on interaction patterns and tooltip behavior, please refer to the [tooltip](../foundations/best-practices/ui-elements/using-tooltips.md).

The calendar also supports tooltips for the following elements:

- Today
- Non-working days
- Previous/next
- Month and year.

*Image: Date picker with calendar popover showing tooltips for calendar elements Open Picker, Today, Previous Month, Year, and Non-Working Day.*

Date picker tooltips

## Responsiveness

### Date picker sizes

The date picker adapts to different screen sizes and interaction modes to remain usable and efficient across all devices. Its responsive behavior ensures consistent date selection regardless of form factor.

- **Compact** reduces component dimensions to display more information within the interface, making it suitable for devices operated with a mouse and keyboard.
- **Cozy** provides larger component dimensions optimized for comfortable fingertip interaction, making it ideal for touch-operated devices.

For more information, see [Content Density (Cozy and Compact)](../foundations/visual/cozy-compact.md).

### Size S (Smartphones)

On mobile phones, the calendar opens in cozy mode and a full-screen dialog to optimize the experience for small screens. The dialog title uses the input field’s label. If no label is provided, it defaults to “Select”. Selecting a date updates the input field and closes the dialog. A *Cancel* button in the footer allows users to close the dialog without making a selection.

*Image: Two smartphone screens showing a date picker field labeled 'Select Departure Date' with a calendar icon button, and a full-screen calendar dialog titled 'Select Departure Date' with Nov 4 selected and a Cancel button in the footer.*

Date picker on smartphone in cozy mode

### Size M and L

On size M (tablets) and L (desktops), the date picker opens as a popover containing a calendar. Selecting a date updates the value in the input field and closes the popover. Clicking anywhere outside the popover cancels the interaction and dismisses it without changing the value. Only one date can be selected. For multiple date selection, refer to the [calendar](calendar.md).

*Image: Two date pickers with open calendar popovers showing a compact layout on the left and a cozy layout on the right, which appears larger and more touch-friendly, with Nov 11 selected in both calendars.*

Date picker in compact and cozy mode

## Accessibility

SAP follows international standards, such as WCAG and WAI-ARIA, and strives to make our business solutions accessible and inclusive.

For more information, see Accessibility in SAP Fiori and the Accessibility Design Tools Handbook.

### Keyboard navigation

The following keyboard combinations are supported by the SAPUI5 date picker component.

| Key Combination | What it Does |
|---|---|
| **Tab** | Moves the focus to the Input field and the date picker popover remains closed. If the focus is already on the input field, the focus is moved to the next UI element.<br>If the date picker popover is open and focus is there, the Tab key navigates between the elements inside the popover. |
| **Shift \+ Tab** | Backward navigation. |
| **Alt \+ Up Arrow or**<br>**Alt \+ Down Arrow** | If the picker popover is closed, it opens and the focus moves to the calendar.<br>If the picker popover is opened, it closes and the focus moves back to the input field. |
| **F4** | If the picker popover is closed, it opens and the focus moves to the calendar.<br>If the picker popover is opened, the view is changed to month selection. |
| **Shift \+ F4** | If the picker popover is opened, the view is changed to year selection. |
| **Enter** | If the picker popover is open, selects the focused date and closes the popover. |
| **Esc** | If the picker popover is open, it closes without making a selection. |
| **Home**<br>**End** | If the focus is on the input field, the cursor moves to the first/last position. |
| **Right Arrow**<br>**Left Arrow** | If the focus is on the input field, the cursor is moved one position to the right or left. |
| **Ctrl \+ A** | Selects the whole content of the input field. |
| **Delete**<br>**Backspace** | Deletes the character to the right or left of the cursor.<br>If text is selected, it gets deleted. |
| **Shift \+ Right Arrow**<br>**Shift \+ Left Arrow** | Selects the text to the right or left, letter by letter, starting at the cursor position. |
| **Shift \+ Ctrl \+ Right Arrow**<br>**Shift \+ Ctrl \+ Left Arrow** | Selects the text to the right or left, word by word, starting at the cursor position. |
| **Ctrl \+ Right Arrow**<br>**Ctrl \+ Left Arrow** | Moves the cursor to the right or left, word by word. |
| **Ctrl \+ C оr Ctrl \+ Insert** | Copies the selected text to the clipboard. |
| **Ctrl \+ X оr Shift \+ Delete** | Cuts the selected text and copies it to the clipboard. |
| **Ctrl \+ V оr Shift \+ Insert** | Pastes the text from the clipboard to the cursor position. |
| **Page Up**<br>**Page Down** | If the focus is on the input field, the date is incremented or decremented by one day.<br>If the picker popover is opened, the focus is moved to the next or previous month. The focus stays on the same day, if possible. If the month has fewer days, the focus moves to the next possible day before (for example, January 31 will lead to February 28). |
| **Shift \+ Page Up**<br>**Shift \+ Page Down** | If the focus is on the input field, the date is incremented or decremented by one month.<br>If the picker popover is opened, the focus is moved to the next or previous year. |
| **Shift \+ Ctrl \+ Page Up**<br>**Shift \+ Ctrl \+ Page Down** | If the focus is on the input field, it increments or decrements the date by one year.<br>If the picker popover is opened, the date is incremented or decremented by 10 years. |

### Screen reader support

For details on screen reader support and Accessible Rich Internet Applications (ARIA), see the UI5 Screen Reader Support and WAI-ARIA Authoring.

## Content

### Placeholder

A custom placeholder text can be provided in the input field to indicate the expected date format. If no placeholder is provided, the date picker displays a sample date on December 31 of the current year, formatted according to the configured format pattern.

*Image: Two date pickers showing the default sample-date placeholder 'e.g. Dec 31, 2025' and a custom placeholder 'Enter date'.*

Date picker with default and custom placeholder

### Display format

It is possible to customize the formatting of dates in the input. Supported formats include short, medium, and long, as well as specific custom formats. These formats adjust to different local settings that have been configured in the browser.

*Image: Three date pickers showing short, medium, and long date display formats with the values 10/24/25, Oct 24, 2025, and October 24, 2025\.*

Date picker with different display formats

### Value format

The value format defines how the date is parsed and stored internally, and depending on the level of detail specified, also determines which calendar view (days, months, or years) is presented to the user.\
**A.** When set to YYYY-MM-DD, the picker displays days for selecting a date.\
**B.** When set to YYYY-MM, the picker displays months for selecting a month.\
**C.** When set to YYYY, the picker displays years for selecting a year.

*Image: Three date pickers showing date, month, and year selection views with Nov 11, 2025 selected, November 2025 selected, and 2025 selected.*

Date picker value format examples

**Guideline:**

Whenever possible, we recommend using the user's default date format for clarity and familiarity.

### Special dates with legend :badge, info, large, \_, SAPUI5 Only:

Special dates can be marked in the calendar to visually distinguish and communicate their meaning (for example, holidays, booked/unavailable days, events, or reminders). The dates are mapped to a legend that explains their meaning. The legend comes with 20 predefined color placeholders plus the standard colors for today, selected, working, and non-working day. It can appear as a static element that stays visible next to the calendar, or as a dynamic option opened through a *Special Days* button. Choose the static or dynamic presentation based on available screen space and legend complexity.

*Image: Date picker with a calendar popover showing special dates underlined in different colors and explained in a legend as Today, Selected, Working Day, Non-Working Day, and Days 1 through 4\.*

Date picker with special dates and legend

### Localization

The date picker supports left-to-right (LTR) and right-to-left (RTL) reading directions.

*Image: Date picker with an open calendar popover in a left-to-right layout, with weekday headers running from Monday to Sunday and calendar dates arranged from left to right.*

Left-to-right date picker

*Image: Date picker with an open calendar popover in a right-to-left layout, with weekday headers running from Sunday to Monday and calendar dates arranged from right to left.*

Right-to-left date picker

## Features

### Restricted date range

Define a minimum and maximum date to restrict the selectable date range. Only dates within this range can be selected.

*Image: Date picker with a calendar popover showing a restricted date range, with only dates in weeks 28 and 29 of July 2025 available for selection.*

Date picker with a minimum and a maximum date

### Custom initial focus date :badge, info, large, \_, SAPUI5 Only:

By default, the calendar opens with focus on the current day, but the initial focus date can be customized to any target date. For example, when a user is choosing an event end date, the focus can propose a date after the event’s start date, so the user lands in the relevant range.

*Image: Date picker labeled 'Enter end date' with an open calendar popover showing Jul 4, 2025 as the current date and Jul 5, 2025 as the initial focus date.*

Date picker with custom initial focus date

### Current date :badge, info, large, \_, SAPUI5 Only:

The current date can be enabled as a quick navigation through the “Today” button, which jumps the calendar to the current date. When used in month, year or year-range picker view, the calendar navigates to the default date picker view and highlights today.

*Image: Date picker with an open calendar popover showing Oct 1, 2025 selected and a Today button displayed beside the month navigation controls.*

Date picker with “Today” button

### Footer :badge, info, large, \_, SAPUI5 Only:

An optional footer with *OK* and *Cancel* buttons can be added to the date picker popover. When used, the popover remains open until the selection is either confirmed or canceled via these buttons.

Add a footer only when users need to review, confirm, or adjust multiple values before applying the selection (for example, selecting a date and then changing the month or year).

*Image: Date picker with an open calendar popover showing Jul 11 selected and a footer with an OK button and Cancel link in the bottom-right corner.*

Date picker with footer

### Date input shortcuts

A specific date can be entered directly into the input field by typing a shortcut and pressing *Enter* to confirm the selection:

- "today"
- "yesterday"
- “tomorrow”
- “in X days”
- “X days ago”
- “next month”
- “last month”
- “next year”
- “last year”

Note: “Days” can be replaced with “months” or “years” in the relevant shortcuts.

*Image: Three date pickers showing placeholder text 'Enter date', the text 'in 10 days' entered in the input field, and the date 'Nov 14, 2025' displayed in the input field.*

Using shortcuts in the date picker input

### Supported calendars

The date picker supports five calendar types – Gregorian (default), Islamic, Japanese (A), Persian (B), and Buddhist (C).

*Image: Date pickers with calendar popovers showing Japanese, Persian, and Buddhist calendar types.*

Examples of date picker with different calendar types

### Calculating calendar weeks

The calendar allows defining the first day of the week, and the first week of the year. This allows you to select different calendar conventions, such as Default (A), which is based on the active format locale, ISO 8601, Middle Eastern (B), or Western Traditional (C).\
Note: For more information, see the [calendar](calendar.md).

*Image: Three date pickers with open calendar popovers showing different week-start conventions, with weeks beginning on Monday, Saturday, and Sunday.*

Examples of date picker with different calendar options

### Show/Hide week numbers :badge, info, large, \_, Web Components Only:

The date picker allows to hiding the week numbers from the dedicated column to the left of the calendar grid. This is typically used in views where planning by week is not relevant. Whether week numbers are shown depends on the app use case and should be configured accordingly.

*Image: Two date pickers with open calendar popovers showing Nov 4, 2025 selected, with calendar week numbers 44 through 49 displayed in a highlighted column on the left calendar and omitted from the right calendar.*

Date picker with and without week numbers

## Framework Comparison

Some behaviors differ between frameworks due to implementation specifics. The table below summarizes the differences between SAPUI5 and SAP Web Components and lists the framework-specific patterns.

| Feature | SAPUI5 | SAP Web Components |
|---|---|---|
| The date picker can be opened by another component. For more information, see the Open time picker popover by another component section. | Available | Not available |
| Special dates can be marked in the calendar. For more information, see the Special dates with legend section. | Available | Not available |
| The initial focus date can be customized to any target date. For more information, see the Custom initial focus date section. | Available | Not available |
| The “Today” button can be enabled as a quick navigation component. For more information, see the Current date section. | Available | Not available |
| A footer with *OK* and *Cancel* buttons can be added to the date picker popover. For more information, see the Footer section. | Available | Not available |
| The week numbers to the left of the calendar grid can be hidden. For more information, see the Show/Hide week numbers section. | Not available | Available |

## Related Links

#### Guidelines

**Components**\
[Date/Time Picker](datetime-picker.md)\
[Calendar](calendar.md)\
[Date Range Selection](date-range-selection.md)
