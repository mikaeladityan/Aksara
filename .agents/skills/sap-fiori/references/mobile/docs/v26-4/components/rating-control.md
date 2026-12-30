# Rating Control

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/rating-control) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/rating-control/usage)

Component: FioriRating

## Intro

A rating control is used to indicate an average rating for an object. It also allows for users to set their own rating on a numeric scale from 1 (lowest) to 5 (highest).

*Intro 1 (image omitted)* <!-- offline: ../../media/rating-control-01-fd527ef6.png -->

*Rating in a compact layout (left) and in a medium layout (right)*

## Anatomy

**A. Leading Text (Display Only)**

The counter or text supplements the rating of the display-only rating control variant. It can be used to display the number of ratings, the exact rating value, and more.

**B. Icon**

The icons represent the average object rating value through several states: on, off, and half. The states of these icons depict a rating from a scale of one to five. Half stars can be used for read-only state. The star icon is shown by default, and custom icons are supported to provide flexibility.

B. Trailing Text
The counter or text supplements the rating. It can be used to display the number of ratings, the exact rating value, and more. For an interactive rating control, the trailing text can be treated as optional if it is in a form cell or object cell container which conveys the value elsewhere.

While both leading text and trailing text are optional, it is recommended to use at least one label with the rating control component for accessibility.

*Anatomy 2 (image omitted)* <!-- offline: ../../media/rating-control-02-4fdfe7cf.png -->

*Rating control anatomy*

## Behavior and Interaction

For scenarios where users can give a rating, the larger interactive type of the rating control should be used. Users can set their rating by either tapping the stars individually or by holding and dragging their finger horizontally across the stars to choose the desired rating.

*Animation · Behavior and Interaction 3 (image omitted)* <!-- offline: ../../media/rating-control-03-4065a36b.gif -->

*Tap interaction for the rating control*

## Variations

### Read-Only Rating Control

The read-only rating control shows the rating in a small or large non-interactive format. It is designed to be used with other components such as the data table, form cell, or object cell.

*Read-Only Rating Control 4 (image omitted)* <!-- offline: ../../media/rating-control-04-a2116658.png -->

*Large read-only rating control (top), small read-only rating control (middle), and small accented read-only rating control with a custom icon (bottom)*

### Interactive Rating Control

The interactive rating control is a larger tappable variation that enables the user to set the rating of an object. It can be used in a form cell, object cell or in a create form when the user is giving a rating for an object.

*Interactive Rating Control 5 (image omitted)* <!-- offline: ../../media/rating-control-05-0aef2473.png -->

*Interactive rating control (top), disabled interactive rating control (middle), and custom icon interactive rating control (bottom)*

## Resources

Development: Rating Control, [FioriRating](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/rating.html)

SAP Fiori for iOS: [Rating Control](https://www.sap.com/design-system/fiori-design-ios/components/rating-control)

SAP Fiori for Web: [Rating Indicator](https://www.sap.com/design-system/fiori-design-web/ui-elements/rating-indicator)
