# Single Planning Calendar

The single planning calendar is a scheduling control that displays the calendar of a single person or resource over a day, work week, or week.

## Intro

The single planning calendar is a scheduling component that displays the calendar of a single person or resource over a day, work week, or week. Users can view appointments, create new appointments, and delete appointments.

*Image: Screenshot of a digital calendar interface showing a week view layout. Multiple events such as workshops, product demos, customer meetings, and design reviews are scheduled across several days. The calendar header displays the date range August 24, 2016 to August 30, 2016, with navigation options for day, work week, week, and month views. Colored blocks represent different appointments and reminders throughout each day.*

Single planning calendar

## When to Use

**Do**

Use the single planning calendar to:

- Enable users to schedule or monitor the calendar of a single person or resource.
- Offer multiple calendar views (day, work week, week, month).

**Don't**

- Compare objects of the same type over a given period (for example, appointments for multiple people or resources). In this case, use the [planning calendar](planning-calendar.md).
- Schedule mainly all-day appointments when you don't need an hour axis. In this case, use the [planning calendar](planning-calendar.md).
- Display complex graphical representations, or build planning applications involving activities, resources, hierarchical project structures, relationships, and so on. In this case, use the [Gantt chart](gantt-chart.md).

## Anatomy

The single planning calendar consists of the following components:

*Image: The image shows a digital calendar interface labeled "My Calendar" with a weekly view selected from Monday to Sunday. Various appointments are scheduled across multiple days. Numbered callouts highlight different interface elements like navigation controls and calendar grid.*

Single planning calendar anatomy

**1\. Header:** Contains the toolbar and the navigation.\
**2\. Toolbar:** Consists of the calendar title (optional) and the toolbar actions (app-specific actions, view switch, and legend).\
**3\. Navigation:** Contains back and forward arrows, the *Today* button, a date interval link, and the date strip.\
**4\. Date strip:** The horizontal axis of the calendar grid, showing the currently visible day or days. Non-working days are a darker color.\
**5\. Timeline:** The vertical axis of the calendar grid, showing the hours.\
**6\. Calendar grid:** The calendar contains the appointments and all-day appointments, and is controlled by the selected view. Non-working days have a darker background color in the calendar grid.\
**7\. "Now" marker:** The "now" marker is a horizontal line through the calendar grid, which indicates the current time. The current time is visible on the timeline. If the current time falls within 15 minutes of a full hour, it replaces the full hour.

**Hint:**

Load the sap.ui.unified library to prevent delays.

## Components

### Toolbar

The calendar toolbar is based on the responsive [overflow toolbar](toolbar-overview.md). All elements are optional, and you need to add them explicitly. The view switch can be a segmented button (four views or less) or a select component (five views or more).

**A:** Title**\
B:** App-Specific Actions\
**C:** Legend\
**D:** View-Switch

*Image: The image shows a calendar application toolbar labeled "My Calendar" in the title on the left (A). On the right side, there is a "Create" button (B) followed by a legend icon button (C) and a segmented button for view siwtch (D). The available views are "Day," "Work Week," "Week" (currently highlighted), and "Month."*

Toolbar structure

### Legend

To show the types for days and appointments, the planning calendar uses a specific legend control (sap.m.PlanningCalendarLegend).\
Users open the planning calendar legend using a standard legend button in the toolbar ( :icon-legend ). Like all other toolbar actions, you must add the legend button explicitly.\
The planning calendar legend has two non-collapsible sections containing legend elements. By default, these are called  *Calendar*  and *Appointments,* but you can change the titles. If no elements are available for a section, it isn't displayed.

**Hint:**

You can configure the section names using the itemsHeader and appointmentItemsHeader properties.

**A. Popover Title:** You decide which container to use. We recommend a popover to keep the context, but a dialog or [dynamic side content](dynamic-side-content.md) are also valid options.

**B. Calendar Section:** Contains four standard legend items: *Today*, *Selected*, *Working Day* and *Non-Working Day*. You can switch off unused items via the standardItems property. Add the *Selected* element to the legend when the calendar is in *1 Month* mode on smartphones. The component doesn't do this automatically.

**C. Special Days:** You can define special days that get a highlight in the date strip. You must manually add the special day colors to the legend; they aren't added automatically.

**D. Appointments Section:** The *Appointments* section contains the color values for the available appointment types. You must explicitly define which color represents which type.

*Image: Legend popover with two sections. Calendar section containing standard legend items like Today or Working Day and Appointments Sections containing the color values for different appointment types.*

Legend in popover

**Guideline:**

Ensure that colors are used consistently within your product area.

### View Switch

The view switch allows users to switch between different time intervals. The default views are *Day*, *Work Week*, *Week*, and *Month*. You can choose which views to include, depending on the use case.

Depending on the number of available calendar views, the view switch can be a segmented button (four views or less) or a select component (five views or more). The select component comes with a visible label to fulfill accessibility requirements.

*Image: The image shows a digital calendar interface titled \&#34;My Calendar\&#34; displaying events for August 27, 2016\. The layout presents hourly time slots from early morning through late evening in a clean, minimal design. Visible events include \&#34;Night Shift,\&#34; \&#34;SQ Spotlight Series,\&#34; \&#34;Sync,\&#34; \&#34;Q1 Plan,\&#34; and \&#34;Customer Meeting.\&#34; Navigation options such as Create, Day, Week, Work Week, and Month appear at the top right of the interface.*

*Image: Screenshot of a digital calendar interface showing a week view layout. Multiple events such as workshops, product demos, customer meetings, and design reviews are scheduled across several days. The calendar header displays the date range August 24, 2016 to August 30, 2016, with navigation options for day, work week, week, and month views. Colored blocks represent different appointments and reminders throughout each day.*

*Image: A digital monthly calendar interface displays a busy schedule of meetings, workshops, and releases. Color-coded event blocks span multiple days across the month of August 2016\. The layout includes navigation controls for day, work week, week, and month views at the top right. Various labels such as Release 2607, Workshop, Training Workshop, and Weekly Review are visible throughout the grid. The overall scene conveys organized time management and professional planning.*

#### Month View

In month view, all appointments for each day have the same width and height. Each grid cell can hold up to 4 appointments in compact mode and 3 in cozy mode. Users can access remaining appointments with a *\# More* link (for example, *2 More*). In month view, all-day appointments look and behave like regular appointments.

#### Custom View

You can also create custom views by setting a different number of visible columns in the grid. We recommend doing this only if your use case really requires it. You must also ensure that any custom views are responsive. For anything over 7 days, provide an alternative view for size S.

*Image: The image shows a digital calendar interface labeled "My Calendar" displaying events for August 24, 2016 to September 7, 2016\. Multiple color-coded entries such as "Workshop", "Product Demo", "Customer Meeting", "Design Review", and "Weekly Review" are arranged in time slots across several days. A highlighted date tab reads "Wed 26" and a dropdown in the corner shows "10 Days" as the current view. The layout emphasizes organized scheduling, reminders, and time management in a clean, modern UI.*

Custom view with 10 days in size L

*Image: A digital calendar interface displays a week of scheduled events in a vertical layout. The view is set to three days, showing dates from August 24, 2026 to August 26, 2026, with time slots from 8 AM to 4 PM. Various meetings and activities such as Release 2026, Retro, Workshop, Customer Mt, Onboarding, Design Review, Reminder, Sync, Product Dt, and Workshop Room 105 are arranged in colored blocks. The design uses a clean white background with pastel event colors for easy visual distinction.*

Custom view with 3 days in size S and cozy mode

**Hint:**

If you don't set a view, the single planning calendar renders the week view. If you set only the day view, the week view isn't visible.

### Appointments

Each appointment can have an icon or image, a title, and a subtitle. If there isn't enough horizontal space for the text, it's truncated. If an appointment has an icon, the icon remains visible as long as there's space for it, even if that doesn't leave enough space for the title. If there isn't enough vertical space, the subtitle isn't shown. The subtitle isn't shown in the month view.

You can set up to 20 appointment types. Each type has its assigned color. Always choose appointment types with contrasting colors. Make sure each type is also represented as text, not only by color.

**A:** Color indicator\
**B:** Icon or image\
**C:** Title\
**D:** Description

*Image: The image shows a rectangular appointment with a color indicator on the left (A), the text "Workshop" (C) and "Room 105" (D) centered inside. A small icon resembling a group of people appears to the left of the word "Workshop (B)."*

Appointment structure

#### Timed Appointments

**A: Appointment height:** Appointments vary in height, depending on their duration, and in width, depending on how many appointments take place simultaneously. The minimum height corresponds to a 30-minute appointment.\
**B: Tentative appointments:** Setting an appointment to tentative turns the outline into a dotted stroke.

*Image: The image displays two appointments. The first appointment is outlined in pink and contains the text "Meeting 5 min" (A). The second appointment is outlined in blue and contains the text "Customer Meeting" (B).*

Timed appointments

#### All-Day Appointments

All-day appointments span 24 hours. They appear in a dedicated area below the date strip and above the first hour of the timeline.

There's no height limit for the all-day appointments area. However, if your use case involves a lot of all-day appointments and their area takes up most of the screen, consider using the [planning calendar](planning-calendar.md) instead.

All-day appointments that span multiple days display chevron arrows to indicate their range. A right arrow signals that the appointment continues into the following day or days. A left arrow signals that it started on a previous day.

*Image: Four Reminder appointments labeled A through D. A: Pink, both left and right arrows visible. B: Orange, right arrow only. C: Purple, left arrow only. D: Dark blue, no arrows.*

All-day appointments

## Behavior and Interaction

### Calendar Navigation

The date interval link in the navigation shows the visible period. Clicking the link opens a date picker, which helps users navigate quickly to a specific day or week. Clicking the *Today* button takes users to the period containing the current day.

### First Day Of The Week

You can set the day that displays as the first day of the week in the week and month views. Valid values are 0 to 6, starting with Sunday. If no value is set, the locale default is used.

### Working Hours

You can set working hours in the single planning calendar (properties: startHour, endHour). Non-working hours then have a different background and can be hidden (property: fullDay). You can also give users the option to toggle between working and non-working hours. We recommend adding a toggle button to the toolbar (you must add it explicitly).

*Image: A digital calendar interface displays a week view with multiple events and meetings organized by time. The layout shows colored blocks for activities such as product demos, workshops, design reviews, and customer meetings. The visible date range at the top reads August 24, 2026 to August 30, 2026, with Wednesday 26 highlighted. Time slots are marked along the left side, and navigation options like Day, Work Week, Week, and Month appear at the top right.*

*Image: Digital calendar interface displays a week view from August 24, 2016 to August 30, 2016\. Multiple colored events such as release planning, workshops, product demos, design reviews, and customer meetings are scheduled across different days. Time slots are shown along the left side, with entries like reminders and sync sessions spanning various hours. The layout emphasizes organized time management and professional scheduling.*

### Sticky Header

To keep the context when users scroll down the calendar, you can keep the header area fixed at the top of the screen (property: stickyMode).

At app level, you can make the entire header area sticky (value: All) or only the navigation area (value: NavBarAndColHeaders).

### Creating an Appointment

**A:** Sample dialog for creating timed appointments**\
B:** Sample dialog for creating all-day appointments

*Image: Side-by-side user interface panels show a create appointment form comparison. Each panel includes fields for title, location, date, time, all-day option, and type selection. The visible dates are Aug 24, 2026 with times 9:00 AM and 9:30 AM, and the type field is set to Team Meeting. Subtle differences appear in the all-day checkbox state and date icon styling between the two forms.*

Sample dialogs for creating an appointment

#### Creating Timed Appointments

We recommend offering a *Create* action in the toolbar. You must implement the UI for creating the appointment at app level. The component provides only the underlying functionality for creating appointments. For most use cases, we recommend a dialog (see the sample dialog below).

#### Creating All-Day Appointments

You must add the option to create all-day appointments at app level. Consider using a switch or checkbox that automatically sets the appointment start and end time to 00:00. We also recommend reflecting this in the appointment creation UI. For example, offer a date picker instead of a date/time picker for selecting the start and end of the appointment (as shown in the sample dialog).

### Viewing Appointment Details

You must implement the UI for viewing appointment details at app level. The component provides only the underlying functionality for displaying appointment details. We recommend using a popover to keep the context for users (see the sample popover below).

*Image: The image shows a digital calendar interface titled "My Calendar" displaying a week view from August 24, 2016\. Multiple colored blocks represent events such as Release 2008, Workshop, Bento, Spotlight Series, Weekly Review, and Customer Meeting. A pop-up details a Workshop event with location Room 105 and time Aug 24, 2016, 10:00 AM, including options for All Day and Design Reviews.*

Sample popover for viewing appointment details

### Zooming

To make appointments easier to read, you can implement the zoom behavior using a [button](button.md), [step input](step-input.md), or [slider](slider.md).\
The scaleFactor property controls the zoom level. It accepts values from 1 to 6\. The number represents a multiplier for the height of the rows.

### Drag and Drop

You can enable drag and drop for moving appointments (property: enableAppointmentDragAndDrop). Moving an appointment changes its start and end times (for example, if an appointment is scheduled from 1:00–2:00 PM, users can drag it and change the time slot to 2:00–3:00 PM). When dragged, the appointment is shown as a ghost element on the mouse cursor. A placeholder indicates the target drop area.

Appointments can also be dragged from or to the all-day appointments area. When users drag an all-day appointment to the planning area, a placeholder shows the appointment duration after dropping (default = 1 hour). Similarly, dragging a regular appointment to the all-day appointments area transforms it into an all-day appointment (default = 1 day).

For desktop devices, you can also enable the following options:

- Allow users to create appointments by clicking, dragging, and releasing on an empty space in the content area (property: enableAppointmentsCreate).
- Allow users to change the duration of an appointment by clicking and dragging one side of the appointment (property: enableAppointmentsResize).

**Warning:**

To comply with the WCAG 2.2 accessibility standard, you must offer an alternative to the drag and drop feature. Provide direct access via keyboard shortcuts, which enables single pointer users to use virtual on-screen keyboards. Alternatively, use a popover for appointment information and a dialog for creating appointments. For an example, see Single Planning Calendar – Create and Modify Appointments.

*Image: A digital calendar interface displays a full workweek view with multiple events arranged by time and day. Color-coded blocks show meetings such as Release 2008, Retro, Workshop, Customer Metrics, Product Demo, Onboarding Steps, Spotlight Series, Weekly Review, and Team Meeting. The layout includes navigation controls for Day, Week, Work Week, and Month views, along with reminders and sync entries. The design suggests organized time management and project planning in a professional setting.*

Drag and drop

### Multiple-Day Selection Mode

You can enable multiple day selection, which can be useful for operations like copy and paste.

To fulfill accessibility standards, we recommend using a selection mode toggle button in combination with keyboard shortcuts.

For an example, see Single Planning Calendar – Multiple Date Selection.

#### Selection Mode Toggled On

Clicking on a day or pressing **Space** selects the focused day. Clicking or pressing **Space** on the same day again deselects it.

Selecting a start and end date while holding **Shift** automatically selects all days in between. Holding the **Shift** key and moving the focus with the arrows extends the selection. Clicking the calendar week in the month view selects all days of the week.

#### Selection Mode Toggled Off

Users can select multiple days by holding the **Cmd/Ctrl** key while clicking. Selecting a start and end date while holding **Shift** automatically selects all days in between.

*Image: The image shows a digital calendar interface titled "My Calendar" displaying a week view from August 22 to August 28, 2016\. Multiple colored event blocks such as "Release 2008," "Workshop," "Customer Meeting," and "Weekly Review" are arranged across different days and time slots. Interface controls for views like "Day," "Work Week," and "Month" appear at the top, along with options to create, copy, paste, and delete entries. The overall layout emphasizes organized scheduling and time management in a clean, professional design.*

Multiple day selection in week view

*Image: Screenshot of a digital calendar interface titled My Calendar showing a month view for August 2016\. Multiple color-coded events such as workshops, reviews, syncs, and meetings are arranged across the days. The interface includes navigation controls for Today, Day, Week, and Month views, as well as options to create, copy, and print. The layout emphasizes organized scheduling and time management in a clean, minimalist design.*

Multiple day selection in month view

## Responsiveness

The single planning calendar is responsive and supports the cozy and compact [density modes](../foundations/visual/cozy-compact.md).

On smaller screens, the custom toolbar uses the overflow behavior of the standard SAP Fiori [toolbar](toolbar-overview.md#overflow-generic). If the available actions don't all fit on the toolbar, an overflow menu button appears on the right of the toolbar. The rightmost actions move into the overflow menu first.

*Image: calendar interface showing a week view layout. Multiple colored event blocks are arranged across days and time slots, including meetings, reviews, workshops, and reminders. The interface header displays navigation controls and view options such as Day, Week, Work Week, and Month. Text labels like "My Calendar" and various event titles are visible, illustrating a busy professional schedule.*

Single planning calendar \- Size L

*Image: The image shows two digital calendar interfaces displayed side by side, labeled "My Calendar" and "Calendar Title." Each calendar presents a weekly grid layout with time slots from morning to evening and multiple color-coded events such as "Release 2608," "Reminder," "Retro," "Design Review," and "Customer Meet." The dates visible include August 24, 2026 to September 2, 2026, with a highlighted day labeled "Wed 23." The overall design uses a clean, modern interface with pastel event blocks and clear typography for improved schedule visualization.*

Single planning calendar \- Size M and Size S

## Resources

#### Guidelines

- [Planning Calendar](planning-calendar.md) (guidelines)
- [Date Picker](date-picker.md) (guidelines)
