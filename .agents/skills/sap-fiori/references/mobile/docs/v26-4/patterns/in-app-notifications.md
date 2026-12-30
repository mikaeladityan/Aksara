# In-App Notifications

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/in-app-notifications) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/in-app-notifications/usage)

## Intro

In-app notifications are brief, one-way messages, alerts, or updates tied to a specific event, delivered to users while they are actively using the app. They help users stay informed and respond when needed, without interrupting their current task, and can be read, acted on, dismissed, or ignored.

*Intro 1 (image omitted)* <!-- offline: ../../media/in-app-notifications-01-561abfb6.png -->

*Notification bell icon on compact (left) and medium (right) screens*

## Usage

**Do**

- Use in-app notifications to inform users about events that are relevant to them and may require their attention or action while they are using the app.
- Use in-app notifications for:

  - **Reminders**: upcoming events, deadlines, approvals, payments, or pending tasks that need the user’s attention.
  - **Alerts**: time-sensitive or business-critical information the user should be aware of.
  - **Updates**: meaningful changes to items the user is following or responsible for, such as status or workflow progress.

**Don’t**

Don't use in-app notifications as a substitute for push notifications. If an event occurs when the user is not actively using the app, use a push notification instead.

**Top tips**

- In-app notifications should provide value to users. Keep notifications concise, clear, and relevant to the user.
- Let notifications persist on the notifications page until the user reads or clears them.
- Keep in-app notifications non-interruptive. Let users check them at their own pace rather than interrupting their current task.

## Anatomy

### Notification Pattern

**A. Notification Icon (Entry Point)**

The notification bell icon is the entry point for the notifications page. We recommended placing the notifications icon in the app bar on the home screen. Alternatively, the notifications icon can be placed in another navigation component such as the navigation rail or navigation bar.

**B. Notification List Actions**

The notification list page contains optional icon buttons in the app bar for additional actions such as “Sort”, “Clear All” or “Settings”.

**C. Group Header**

Notifications can be grouped into collapsible sections sorted by date (default) or by importance.

**D. Notification Item**

Notifications are displayed as list items on the notifications page.

*Notification Pattern 2 (image omitted)* <!-- offline: ../../media/in-app-notifications-02-2dffc807.png -->

*Notifications page*

### Notification Item

**A. Unread Indicator**

New, unread notifications are marked with a blue dot.

**B. Avatar**

An avatar can be displayed as a visual representation of the nature or cathegory of the notification.

**C. Title**

The notification title is a concise summary of the notification.

**D. Action**

An action button can be used for dismissing the notification or for triggering related legacy actions.

**E. Description**

The description provides supporting text with additional context.

**F. Tags and Labels**

Tags and status info labels can be used to display other important bits of information about the notification such as priority, category or timestamp.

*Notification Item 3 (image omitted)* <!-- offline: ../../media/in-app-notifications-03-3a972b00.png -->

*Notification item*

## Behavior and Interaction

##### Navigation

Tapping on the notification bell icon navigates the user to the notifications page, which displays a scrollable list of notification items.

Depending on the nature of the notification, tapping on a notification item either takes the user directly to the place in the app where they can take action or to a detail view. The notification detail view allows users to read the full title and description of the notification along with any additional information and actions.

*Navigation 4 (image omitted)* <!-- offline: ../../media/in-app-notifications-04-7c476c05.png -->

*Navigating from home screen (left) to notifications page (middle) to notification detail view (right)*

##### Notification Actions

Users should be able to sort, dismiss and clear all notifications easily. Other legacy actions can be implemented based on the nature of the notification.

*Notification Actions 5 (image omitted)* <!-- offline: ../../media/in-app-notifications-05-2a32e6e2.png -->

*Tapping on "Clear All" (left) to delete all notifications triggers confirmation dialog (right)*

## Adaptive Design

On large and expanded screens, notifications can be displayed in the supporting pane.

*Adaptive Design 6 (image omitted)* <!-- offline: ../../media/in-app-notifications-06-0abbcbf2.png -->

*Supporting pane on large screen showing notifications (left) and notification detail view (right)*

## Resources

SAP Fiori for Web: [Notifications](https://www.sap.com/design-system/fiori-design-web/v1-151/ui-elements/notification-center)
