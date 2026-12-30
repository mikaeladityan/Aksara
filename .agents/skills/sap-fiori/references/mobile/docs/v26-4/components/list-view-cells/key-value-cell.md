# Key Value Cell

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/list-view-cells/key-value-cell) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/list-view-cells/key-value-cell/usage)

Component: FioriKeyvalueCell

## Intro

The key value cell is a simple key/value pair cell. It is ideal for displaying sets of data that also need to display their labels. It can be collapsed if content overflows.

*Key value cell on mobile (left) and on tablet (right) (image omitted)* <!-- offline: ../../../media/key-value-cell-01-42e95623.png -->

*Key value cell on compact screen (left) and expanded screen (right)*

## Usage

**Do**

Use a key value cell to display a piece of information with its label.

**Don't**

- Don’t use the key value cell to display an image.
- Don’t use the key value cell to display text content that is not related to a property.

## Anatomy

**A. Key Label**

This is the property name that identifies what the value is representing.

**B. Value**

Value is used to show the data for a property. This could be pre-defined values or input created by users. If there is a specific action associated with it, for example, phone number or email address, the value should be a button color.

**C. Expand/Collapse Icon**

When the value text exceeds six lines, it’s truncated at the end of the sixth line, and an expand icon shows up. Users can tap the expand icon to view the rest of the value text. When the cell is expanded, a collapse icon replaces the expand icon.

*Key value cell anatomy (image omitted)* <!-- offline: ../../../media/key-value-cell-02-fc78616d.png -->

*Key value cell anatomy*

## Variations

### Key Value Cell – Plain Text

Use this variant if the value is plain text within six lines.

*Key Value Cell – Plain Text 3 (image omitted)* <!-- offline: ../../../media/key-value-cell-03-360f3c39.png -->

### Key Value Cell – Collapse/Expand

Key value cells have a maximum height of six lines of value text. If the content is more than six lines, it is truncated at the end of the sixth line and an expand icon appears on the top right corner of the cell. Users can tap to expand/collapse the cell to view all the text.

*Expand and collapse behavior (image omitted)* <!-- offline: ../../../media/key-value-cell-04-812b5fb4.png -->

*Expand and collapse behavior*

### Key Value Cell – Actionable Text

In general, the key value cell is for display only. Tap to drill down is possible, though it depends on the context. If the value displayed has a specific action associated with it, for example, phone number or email address, tapping on the cell would trigger that action, for example, call that phone number or send an email to that address.

*Blue text indicates an actionable item (image omitted)* <!-- offline: ../../../media/key-value-cell-05-a16f6ac5.png -->

*Blue text indicates an actionable item*

## Adaptive Design

### Compact Screen

On compact screens, the key value cell should be displayed as one full-width column.

*A list of key value cells on phone (image omitted)* <!-- offline: ../../../media/key-value-cell-06-96737fdd.png -->

*A list of key value cells on phone*

### Tablet

On expanded screens, key value cells can be displayed as one or two columns.

##### One-Column Layout

*A list of key value cells on tablet (image omitted)* <!-- offline: ../../../media/key-value-cell-07-1c724d18.png -->

*A list of key value cells on expanded screen*

##### Two-Column Layout

Key value cells can be displayed in a two-column layout on expanded screens to take advantage of screen space. Only use the two-column layout when the cells in this group have relatively consistent height among all the rows. This layout is only recommended for a group of items with short value text. Avoid having expandable key value cells in a two-column layout.

*Key value cells in two-column layout on tablet (image omitted)* <!-- offline: ../../../media/key-value-cell-08-afa18a28.png -->

*Key value cells in two-column layout on expanded screen*

## Resources

Development: [FioriKeyValueCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/keyvaluecell.html), [KeyValueCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/key-value-cell.html)

SAP Fiori for iOS: [Key Value Table View Cell](https://www.sap.com/design-system/fiori-design-ios/components/table-view-cells/keyvaluetableviewcell)
