# Grid List

The grid list displays a set of items. Whereas the list and the responsive table display the items in rows, the grid list displays the items as rectangular boxes on a grid.

## Intro

The grid list displays a set of items. Whereas the [list](list-overview.md) and the [responsive table](responsive-table.md) display the items in rows, the grid list displays the items as rectangular boxes on a grid. This makes it ideal for displaying visual content, such as [images](image.md), [charts](chart.md), or [object cards](cards.md#object-card).

*Image: Grid list*

## When to Use

### Use the grid list if:

- You want to display a set of homogeneous items.
- The rectangular format of the items is better suited to your content than [tables](../foundations/best-practices/ui-elements/tables/table-overview.md) or [lists](list-overview.md).
- The focus is on complete items, not cells.
- Your items mimic the format of existing objects (such as business cards).
- Users need to sort, group, or filter the items.

### Don’t use the grid list if:

- Your content isn’t suitable for a card-like format. If you need to display a lot of detail or if your content is very text-heavy, use a [table](../foundations/best-practices/ui-elements/tables/table-overview.md) instead.
- You expect to show more than 1.000 items. For better performance, use the [grid table](grid-table.md) or [analytical table](analytical-table-alv.md) instead.
- You need an overview of a large amount of data. In this case, consider using a [chart](chart.md).
- You only need the grid-style layout. In this case, use a layout container, such as the [flexible grid](../page-types/page-layouts/flexible-grid.md).

## Components

*Image: Grid list components*

1. [Title bar](grid-list.md) or toolbar
2. [Filter infobar](grid-list.md) (optional)
3. [Items](grid-list.md)
4. [*More* button](grid-list.md#more-button-optional) (optional)
5. [Footer](grid-list.md#footer-optional) (optional)

### 1\. Title Bar

The title bar contains the [title](title.md) of the grid list and an item counter.

Instead of a a title bar, you can use a [toolbar](table-bar.md). The toolbar can have the following elements:

- [Title](title.md) and an [item counter](table-bar.md#title) or [a selection and item counter](table-bar.md#title)
- [Variant management](variant-management.md)
- [Actions](../foundations/best-practices/global-patterns/action-placement.md), such as *Add* or *Edit*.
- A [segmented button](button.md) for switching views
- A button to open a [view settings dialog](view-settings-dialog.md)

*Image: Title bar*

*Image: Toolbar instead of title bar*

**Guideline:**

- Use a [title](title.md) if you need a counter, [toolbar](table-bar.md) actions, or [variant management](variant-management.md). To avoid repeating text, you can also use a generic title text, such as *Items*.
- Don’t show the title bar at all if all these elements are already available nearby ([title](title.md), counter, [variant management](variant-management.md), [toolbar](table-bar.md)).\
  Example: An [object page](../page-types/floorplans/object-page.md) section contains only one grid list. In this case, add the item count and the [toolbar](table-bar.md) to the section header.
- For the item count, apply the following:

  - Use the format: \[Title\] (\[count\])\
    Example: *Items (234)*
  - Include all the items that a user can reach by scrolling, except group headers.
  - Remove the item count if no items are displayed.
- For the selection and item count, apply the following:

  - Use the format: \[Title\] (S*elected: \[count of selected items\] of \[item count\]*)\
    Example: *Items (Selected: 22 of 234\)*
  - Include all the items that a user can reach by scrolling, except group headers.
  - Remove the selection and item count if no items are selected.
- If you are using a *More* button, don’t show a count on the title bar. Show the count below the *More* button instead.
- Keep the title bar sticky (sap.f.GridList, property: sticky).

**Hint:**

Assistive technologies (such as screen readers) use the title to create a hierarchical site map for faster navigation. In addition, screen readers use the title as the label for the table.

If you don’t use a title (for example, to avoid repetition), make sure that the table is connected to another meaningful on-screen text that can be used as a label for assistive technologies. You can do this using the method addAriaLabelledBy.

### 2\. Filter Infobar (Optional)

The filter [infobar](infobar.md) shows information on the filter settings.

*Image: Filter infobar*

**Guideline:**

Display the filter infobar when the grid list is filtered.

### 3\. Items

A grid list item can contain any content. This can include single controls or a combination of controls (for example, using layout containers).

A grid list can contain different item types. For example:

- Sales orders and purchase orders
- Items in display mode and single items in edit mode

You can [highlight items](grid-list.md#highlighting-items) and show an [item state](grid-list.md#item-states) (such as “unread” or “locked”).

*Image: Example of a grid list item*

**Guideline:**

- Ensure that items can be identified. For example, add a title and subtitle.
- If the item has an ID and a description, use the title for the description and the subtitle for the ID.
- Avoid truncation. Use wrapping instead.
- Since no specific item templates are available, we recommend following the guidelines for [object cards](cards.md#object-card).

*Image: Another example of a grid list item*

#### Highlighting Items

To show that an item needs attention, you can display a highlight indicator to the left of the item.\
(sap.m.ListItemBase, property: highlight)

*Image: Highlighted item*

**Guideline:**

- Use highlighting to indicate:

  - A value state, such as red for an error or orange for a warning. In this case, use [semantic colors](../foundations/visual/colors/colors.md#semantic-colors).
  - Additional information, such as blue to highlight newly added items. In this case, use [semantic colors](../foundations/visual/colors/colors.md#semantic-colors).
  - Industry- / process-specific states, such as “Out of Stock” or “Excess of Inventory”. In this case, use [indication colors](../foundations/visual/colors/colors.md#indication-colors).
- Provide information within the item to explain why it is highlighted, ideally in the same color. The highlight is just a visual cue. It doesn’t tell users *why* the item has been highlighted.
- For more details on the usage of highlight colors, see How To Use Semantic Colors / Industry-Specific Colors.

#### Item States

Show the different item states as follows:

**State**

Unread

**How to Display**

Shows most content in bold.

sap.f.GridList property: showUnread

```
sap.f.GridListItem
```

property: unread

*Image: Unread item next to a read item*

**Guideline:**

- Show only one state at a time.
- For detailed guidelines on the different states, see the [item state guidelines for the responsive table](responsive-table.md#item-states).

[Modified](../foundations/best-practices/global-patterns/object-handling/manage-objects-with-the-global-flow.md)

Add the string *(Modified)* near the item identifier.

*Image: A modified item*

Error

Add the string *(Contains errors)* near the item identifier.

```
sap.m.ObjectStatus
```

Property: state\
Value: sap.ui.core.ValueState.Error

Highlight the item accordingly

```
sap.f.GridListItem
```

property: highlight

*Image: An item with an error*

Locked

Add a transparent [button](button.md) with the corresponding icon and the text *Locked by \[Name\]* near the item identifier.

Clicking the [button](button.md) opens a [quick view](quickview.md) of the person.

*Image: A locked item*

[Draft](../foundations/best-practices/global-patterns/object-handling/draft-handling.md)

Add a transparent [button](button.md) with the text *Draft* near the item identifier.

Clicking the [button](button.md) opens a [popover](popover.md) showing the timestamp of the last change.

*Image: An item in a draft state*

### “More” Button (Optional)

The [*More* button](grid-list.md#more-button) loads more items. The count below the button indicates the items displayed and the total number of items.

*Image: 'More' button*

### Footer (Optional)

You can use the footer to display additional static information relating to the content.

*Image: Grid list footer*

## Behavior and Interaction

This section covers the following topics:

In addition, see the following guidelines for the [responsive table](responsive-table.md):

*Grid List:*

- [Loading Items](grid-list.md#loading-items)
- [Drag and Drop](grid-list.md#drag-and-drop)
- [Keyboard Navigation](grid-list.md#keyboard-navigation)

*Grid List Items:*

- [Selecting Items](grid-list.md#selecting-items)
- [Clickable Items](grid-list.md#clickable-items)
- [Actions](grid-list.md#actions)
- [Errors and Warnings](grid-list.md#errors-and-warnings)

- [Add Items](responsive-table.md#add-items)
- [Busy State](responsive-table.md#loading-data)
- [Context Menu](responsive-table.md#context-menu)
- [Empty Grid Lists](responsive-table.md#empty-tables)
- [Enabling/Disabling Actions](../foundations/best-practices/global-patterns/messaging/processing-multiple-items.md#enablingdisabling-actions)
- [Export to Spreadsheet](responsive-table.md#export-to-spreadsheet)
- [Grid List in Object Pages](responsive-table.md#tables-in-object-pages)
- [Paste](responsive-table.md#paste)
- [View Settings](responsive-table.md)

### Loading Items

You can load the grid list in “growing” mode.

In “growing” mode, only a limited number of items are loaded when the grid list is initially displayed. Additional items are only loaded (and rendered) on request. This request can be triggered either by [scrolling](grid-list.md#scroll) (preferred) or by clicking the [*More* button](grid-list.md#more-button).

**Guideline:**

- To optimize performance, we recommend showing no more than 200 items at once in the grid list.
- For larger datasets (200 to 1,000 items), use the “growing” mechanism to limit the number of displayed items (property: growing), and make sure that users can filter the data.
- Ideally, use [scrolling](grid-list.md#scroll) to load more items instead of the *More* button (property: growingScrollToLoad).
- Use the [*More* button](grid-list.md#more-button) only if content is shown below the grid list.

**Warning:**

The 200 and 1,000 item limits given here are only recommendations. For a specific app context, the number of manageable items might be far higher or lower.

The actual limits depend on your concrete scenario, including:

- The number of items in the grid list
- The number of displayed data points inside the items
- The complexity of the data points (for example, simple text vs. complex charts)
- Other elements on the page (for example, multiple pages in a flexible column layout, or several tables/elements with more complex rendering on one page)
- The browser being used

#### Scroll

The height of the grid list is defined by the number of items it contains.

The grid list is scrolled together with the page and doesn’t have its own scroll container. When the user scrolls through the page, the title bar and filter infobar can stick to the top of the surrounding layout container\
(sap.f.GridList, property:sticky).

*Image: Sticky toolbar*

**Info:**

The “sticky” feature comes with some limitations:

- It isn’t available on all browsers.
- Certain layout containers suppress the sticky behavior, such as the grid layout. The same happens if the grid list is placed within the object page.

#### “More” Button

The *More* button is the default implementation when growing is switched on (property: growing = true).

*Image: 'More' button with loaded/total items*

**Guideline:**

- Only use the *More* button if your page contains content below the grid list.
- Below the *More* text, show the number of items already loaded and (if possible) the total number items.
- Don’t show an item count on the title bar. Use the count on the *More* button instead.

### Drag and Drop

The grid list offers the same drag and drop features as the [responsive table](responsive-table.md).

However, because the items in the grid list are rearranged after an item is dropped, it isn’t always clear where the item will finally be placed.

**Guideline:**

When dropping items from outside the grid list, adapt the size of the drop indicator to match the target layout of the item.

```
sap.f.dnd.GridDropInfo
```

Property: dropIndicatorSize

In addition, see the corresponding guidelines for the [responsive table](responsive-table.md).

### Keyboard Navigation

The grid list supports the following keyboard navigation options:

- **Arrow keys**: Navigate between items in all directions
- **Page Up** / **Page Down**: Skip several rows
- **Home**: Move the focus to the first item
- **End**: Move the focus to the last item

### Selecting Items

A grid list offers the same [selection modes as the responsive table](responsive-table.md#select)\
(sap.f.GridList / sap.m.ListBase, property: mode).

Exception: A *Select All* checkbox isn’t provided. Users can only select/deselect all items with the keyboard shortcut (**CTRL\+A**).

*Image: An unselected and a selected item in*

*An unselected and a selected item in "multi-selection" mode*

*Image: A selected item in*

*A selected item in "single select master" mode*

**Guideline:**

- For all single selection modes, make sure that one item is initially selected. Otherwise, the user can’t return to the initial state. A selected item can only be deselected by selecting another item.
- For single-selection list-detail scenarios within the [flexible column layout](../page-types/page-layouts/flexible-column-layout.md), use the mode “single select master”. Don’t show an additional “navigated” indicator.
- Avoid the mode “single select left”. It removes the option to click somewhere on the item to select it. Use “single select left” only if you really need two different click areas; a small selection area, and the rest of the item for something else.
- Never disable the selection checkbox (multiple selection) or radio button (single selection). If an action can’t be performed on a specific item, inform the user after the corresponding action has been triggered. For more information, see [Enabling/Disabling Actions](../foundations/best-practices/global-patterns/messaging/processing-multiple-items.md#enablingdisabling-actions).
- If selecting/deselecting all items is important for your app, add a *Select All* [button](button.md) to the [toolbar](table-bar.md). Change the [button](button.md) text to *Deselect All* if all items are selected.

### Clickable Items

The whole item can be clickable. You can define the action triggered by the click, such as opening a [dialog](dialog.md) (sap.f.GridListItem, property: type, value: sap.m.ListType.Active or sap.m.ListType.DetailAndActive).

Active elements don’t have a visual indicator and therefore can’t be differentiated from non-active elements.

Clicks on interactive controls within the item are handled by the interactive control and don’t trigger the event for the item as a whole.

**Guideline:**

- Don’t use the “Active” list item type for navigation, to switch the item to an edit state, or to delete the item.
- You can combine clickable items with [edit](grid-list.md) and [delete](grid-list.md) actions, but not with [navigation](grid-list.md).
- Don’t combine clickable items with single selection. “Active” uses the whole item as a clickable area and therefore can’t be used together with a grid list in “single select master” mode.

### Actions

You can offer actions for the entire grid list, [single items](grid-list.md#actions-on-single-items), and [multiple items](grid-list.md#actions-on-multiple-items).

**Guideline:**

If an action is independent of the selection, show it on the [toolbar](table-bar.md) of the grid list. Examples of such actions are *Add* or *Edit* (in the sense of changing all items to edit mode), *Sort*, *Filter*, and *Group*.

To indicate if an action is available, follow the guidelines for [enabling/disabling actions](../foundations/best-practices/global-patterns/messaging/processing-multiple-items.md#enablingdisabling-actions).

#### Actions on Single Items

You can offer actions for single items either on the toolbar or within the item.

[Delete](grid-list.md), [navigation](grid-list.md), and [edit](grid-list.md) actions for single items are supported by the grid list control (see below).

**Guideline:**

- Offer only one or two actions within the item. In this case, show the action trigger near the content to which it belongs.
- Use a button, unless the action trigger belongs to a link. Hide the action if it doesn’t apply to an item.
- If you offer [delete](grid-list.md), [navigation](grid-list.md), or [edit](grid-list.md) actions for single items, always offer them at item level.

##### *Delete:*

Use the “Delete” mode of the grid list (sap.m.ListBase, property: mode, value: sap.m.ListMode.Delete).

This places a *Delete* button ( :icon-decline) in the top right area of the item.

*Image: 'Delete' button*

**Guideline:**

- Don’t use the “Delete” mode if users typically need to delete multiple items.
- The “Delete” mode can’t be used with the “single select” or “multi select” selection modes.

##### *Navigation:*

Use the “Navigation” item type (sap.m.ListItemBase, property: type, value: sap.m.ListType.Navigation).

This places a navigation indicator ( :icon-slim-arrow-right) in the top right area of the item, and the entire item becomes clickable.

By contrast, clicking an interactive control within an item doesn’t trigger the navigation event. Instead, the corresponding control handles the click event.

*Image: Navigation indicator*

**Guideline:**

- Use the navigation action to navigate to a new page containing item details. In rare cases, you can also use the navigation action for the [category navigation](responsive-table/category-navigation.md) pattern without navigating to another page.
- You can’t use the navigation action together with “[edit](grid-list.md)” or in combination with [click events for the entire item](grid-list.md#clickable-items) (“Active”).

##### *Edit*:

Use the “Detail” list item type (sap.f.GridListItem, property: type, value: sap.m.ListType.Detail).

This places an *Edit* icon ( :icon-edit) in the top right area of the item. Clicking the button triggers the edit event. Use this event to switch the corresponding item to edit mode.

*Image: Edit button*

**Guideline:**

If an edit mode is needed, change your text controls ([labels](label.md), [text](text.md), and [links](link.md)) to [input fields](input-field.md) or other appropriate editable controls as soon as you switch to edit mode, but not before. You can do this by changing the control or, in more complex cases, by exchanging the whole item.

You can’t use the “Edit” list item type together with the “[navigation](grid-list.md)” list item type or in combination with click events for the entire item (“Active”).

#### Actions on Multiple Items

To trigger actions for multiple items:

- Use a multi-selection grid list.\
  (sap.f.GridList, property: mode, value: sap.m.ListMode.MultiSelect)
- Offer the corresponding actions on the [toolbar](table-bar.md) of the grid list.
- Keep the [toolbar](table-bar.md) sticky.\
  (sap.f.GridList, property: sticky)

**Guideline:**

- Don’t offer actions for multiple items if you expect the grid list to usually have fewer than 10 items.
- For mass editing scenarios, provide an *Edit* button. When the user clicks this button, open a dialog for editing the corresponding fields for all selected items. For more information, see [Mass Edit](../foundations/best-practices/global-patterns/object-handling/mass-editing.md).
- In rare cases, you can also offer the corresponding actions in the [footer toolbar](footer-toolbar.md). Do this only for [finalizing actions](../foundations/best-practices/global-patterns/action-placement.md) and if the grid list is the only area on the screen to which actions can be applied.

### Errors and Warnings

Error handling must be implemented by the app team.

For details on displaying errors, warnings, and other messages, see [Message Handling](../foundations/best-practices/global-patterns/messaging/messaging.md).

*Image: Grid list with errors*

**Guideline:**

If the **grid list** contains items with errors or warnings, show a corresponding [message strip](message-strip.md) above the grid list:

- On the message strip, provide information about errors or warnings.
- When issues are solved or when new issues appear, update the message strip accordingly.

Use [item states](grid-list.md#item-states) to indicate errors and warnings for **single items**.

**Hint:**

sap.m.plugins.DataStateIndicator displays a message strip above the table, which shows binding-related messages.

## Responsiveness

The responsiveness of the grid list results from the underlying grid, which is defined by rows and columns. Columns can have a minimum and maximum size or a fixed size. Whenever an additional column fits on the screen, it is added. If a column no longer fits on the screen, it is removed. Items are re-layouted accordingly.

You can also define different configurations for the underlying grid using breakpoints (for example, based on the device types).

### Predefined Layouts

To define the grid layout and behavior, you can use one of the predefined layouts:

- **Grid box layout**: Adds a variable number of columns, depending on the available screen width. Columns have either a fixed width or can “breathe” slightly. All rows have the same height and all items are the same size.
- **Responsive column layout**: The number of columns depends on breakpoints (4 columns for size S, 8 for size M, 12 for size ML and L, 16 for size XL, 20 for size XXL and XXXL). The width of the columns grows or shrinks with the available screen space until the next breakpoint is reached. The row height of the grid is determined by the height of the highest item in the row. The number of rows and columns taken up by an item can differ.

### Custom Grid

Alternatively, you can define your own grid. This gives you much greater flexibility to influence both the layout and the (responsive) behavior of the grid.

The underlying grid defines the available space per item. The width can differ according to the width of the screen (“breathing”) or be fixed. The height can differ according to the content of the item or be fixed.

Items can use one ore more grid cells. Items can also be different sizes (for example, to allow for varying text lengths/wrapping in different items).

**Guideline:**

When defining a custom grid:

- We recommend letting items “breathe” to make better use of the available screen space.
- Make sure that the item adapts to the resulting width/height. For example:

  - Re-layout the item content.
  - Hide less important information.
  - Re-size content, such as [images](image.md) or [charts](chart.md).

When designing an item,

- Use the grid list item as starting point and make sure that the content adapts responsively to a changing item width / height.
- Don’t use other list items. They aren’t responsive enough.
- Use responsive content. For example, use controls that wrap text and configure them accordingly.

## Examples

*Image: Size S*

*Image: Size M*

*Image: Size L*

## Properties

### sap.f.GridList

The following additional properties are available for the grid list:

- inset adds a margin on all sides of the grid list.
- headerText is a simple way to set the title for the grid list. However, this excludes the following:

  - A separate toolbar
  - Variant management
- headerDesign affects the appearance of the header if the theme supports it. Leave the default value as it is.
- footerText adds a small additional row below the table footer or last item. This row can contain text only. Don’t use this property.
- width defines the width of the whole grid list.
- includeItemInSelection uses a click on the whole item to select the corresponding item if the grid list is in a selection mode. This competes with other settings like “Navigation” or “Active” and therefore shouldn’t be used in combination with these two settings.
- enableBusyIndicator automatically shows a busy indicator while data is loaded. (In contrast to the busy property, where the application can control when the grid list is set to busy state)
- modeAnimationOn has no effect. Don’t use it.
- showSeparators has no effect. Don’t use it..
- swipeDirection has no effect. Don’t use it..
- rememberSelections should be set to “false” so that selections are reset or “forgotten” when the user applies, for example, a filter or sort to the table. Only change this behavior by setting the flag to “true” for exceptional cases.
- busy sets the grid list to a busy state. While in the busy state, the entire grid list can’t be used and items can’t be read due to an overlay.
- busyIndicatorDelay defines how long a busy state is shown after the grid list has been set to this state. Use the default value.
- visible shows the grid list (true) or hides it (false).
- tooltip provides a tooltip for the whole grid list. Don’t use it.

### sap.f.GridListItem

The following additional properties are available for sap.m.ColumnListItem:

- selected allows an item to be selected programmatically.
- counter shows a number on the right side of an item. This is used to show the number of subitems, for example.
- Don’t use the busy property.
- Don’t the busyIndicatorDelay property.
- visible shows or hides the item.
- tooltip adds a tooltip to a whole item. The tooltip is only shown on mouse interaction. It won’t work on tablets or smartphones. Don’t use it.

## Top Tips

- Use the grid list only if the content is suitable for a rectangular format.
- Ensure that items can be identified.
- Keep your grid and your items responsive. Consider allowing cards of different sizes to avoid content truncation.
- In your card design, either mimic existing objects like business cards or follow the guidelines for [object cards](cards.md#object-card).

## Related Links

#### Elements and Controls

- [List](list-overview.md) (guidelines)
- [Responsive Table](responsive-table.md) (guidelines)
- [Table Toolbar](table-bar.md) (guidelines)
- [View Settings Dialog](view-settings-dialog.md) (guidelines)
- [Variant Management](variant-management.md) (guidelines)
- [Footer Toolbar](footer-toolbar.md) (guidelines)

#### Elements and Controls

- [List](list-overview.md) (guidelines)
- [Responsive Table](responsive-table.md) (guidelines)
- [Table Toolbar](table-bar.md) (guidelines)
- [View Settings Dialog](view-settings-dialog.md) (guidelines)
- [Variant Management](variant-management.md) (guidelines)
- [Footer Toolbar](footer-toolbar.md) (guidelines)
