# Table Toolbar

The table toolbar always appears above the table. The control is used for key actions that impact the entire table.

## Intro

The table toolbar always appears above the table. Use it for key actions that affect the entire table and for actions that apply to selected items.

*Table toolbar*

## When to Use

**Do**

Use the table when you need to:

- Show a table title.
- Control table settings or views and adjust how much information is shown.
- Apply the same action to selected items.
- Switch between different tables.

**Don't**

Don’t use the table toolbar if:

- The table is used for selection only.
- You want to show all actions within each row.

**Top tip:**

- Include only the actions and content your users really need.
- Keep the predefined order for action groups.
- Don’t move main actions into the overflow.

## Anatomy

*Anatomy of the table toolbar*

1. **Title**: The table title.
2. **Search**: A search field or an action that opens the search field.
3. **Actions**: Actions that apply to the table or to selected rows. Related actions appear in one group.
4. **Separators:** Separators divide action groups. Each visible group begins with a separator, even if the group contains a single action. Only the first group after the search field must not show a separator.

## Responsiveness

To enable responsiveness, use the [overflow toolbar](toolbar-overview.md) control. For more information, see [Toolbar Overview – Responsiveness](toolbar-overview.md#responsiveness).

## Features

### Title and additions

#### Title

A title gives a short, meaningful summary of the content, often in one word. Use the [title](title.md) component to display it.

Use a toolbar title if you need the table toolbar, and the title of the [table](../foundations/best-practices/ui-elements/tables/table-overview.md) is not displayed nearby. To prevent redundancy when another title already provides context, use a generic label for the table title, such as *Items*.

#### Item

You can add an item counter after the title. The counter shows the number of items displayed in the table in parentheses, for example, *(37)*. Remove the counter when no items are shown.

*Title with item counter in the table toolbar*

### Variant management

In tables, a variant stores all the settings that define the table view, such as the column layout, column visibility, sorting, filter settings, and grouping. The [variant management](variant-management.md) component enables users to load, save, and change variants. In most cases, variant management replaces the title.

*Variant management in the table toolbar*

*Title with variant management*

**Guideline:**

If you need both a title and variant management, place the variant management component directly after the title. Insert a separator between the title and variant management.

Using both often leads to truncation issues, so this pattern isn’t recommended.

### Content switch

To switch between different predefined views, use a [select](select.md) or a segmented button. The content switch replaces the title and the variant management component. In the rare case that the content switch is shown together with a title, the content switch follows the title.

A predefined view contains settings for sorting, filtering, grouping, column layout, and column visibility. Nevertheless, in most cases, the content switch is just used for different filter settings like *All*, *Mine*, and *Others*. In this case, make sure that the content switch doesn’t interfere with other filter settings. For example, remove the corresponding filter from the [filter bar](filter-bar.md). If possible, include an item counter per view.

Another common pattern for content switches are views like *By X*, and *By Y,* which are usually defined using group settings.

Use the segmented button and the select control as follows:

- For a limited set of views (2-3), use the segmented button for desktop and tablet devices. Replace it with a select if there is not enough screen space.
- If the number of views can change or is larger than 3, use the select control.

For more information, see [multiple views](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md#content-area) for list reports.

*Segmented button with an item counter*

*Segmented text button to switch content*

*Select control to switch content*

### Search

The search field can be especially useful for tables with a large number of items. Avoid using the search if you have a filter bar or text filters per column. The search field can't be moved into the overflow menu.

For more information, see [Search](search.md).

**Guideline:**

Use a search field only if there is no other way to search within the table (for example, if there is no additional filter bar).

**Hint:**

Although the search field isn’t a group, you can offer it as a group technically to add specific search components.

### Action groups and custom actions

To maintain continuity and consistency across table types, organize related actions into generic action groups so similar operations appear together. Surface only the actions users need. Follow the predefined group order.

When you create a table toolbar, identify the actions your table needs to offer and place them in the defined groups. Use the recommended slots to add application-specific actions within a group without disrupting overall stability and consistency. In metadata-driven components, the toolbar is predefined, and the slots act as insertion points where developers can add custom actions.

You won’t need every action shown in the examples. Use the subset that applies and order and group them accordingly.

Overview of table toolbar groups

**1\. Finalizing actions**\
**2\. Business actions**\
**3\. Modification actions**\
**4\. Personalization**\
**5\. Share**\
**6\. Export**\
**7\. View actions**\
**8\. End slot**

**Guideline:**

- Only disable an action if it can’t be applied to any of the selected items, or if the number of selected items doesn’t match the action. For example, disable *Compare* if only one item is selected.
- If the items are still available after an action is applied, keep them selected.

Only use **finalizing actions**, such as *Save* or *Cancel*, when the table is editable. Place them in the first position in the table toolbar. Semantic actions behave like finalizing actions, though you can also treat them as business actions. Add custom actions between the primary action and the negative action. The primary action doesn’t have to be *Save*, as shown in this example.

Finalizing actions group

**Guideline:**

If there’s no other primary action on the page, you can use an emphasized button for the finalizing action. Otherwise, highlight the most important button in the table toolbar with the ghost button style.

See also:

- [Button](button.md)
- [Action Placement](../foundations/best-practices/global-patterns/action-placement.md)

**Business actions**, such as *Edit* or *Delete*, are transactional actions that operate on the underlying business object, not just the table. These actions are business-specific or modify items in the table. Add custom actions at the beginning or end of the group.

In most cases, pair *Delete* with *Create* and *Remove* with *Add*.

*Create*, *Delete*, *Add*, and *Remove* must never move into the overflow.

See also: [Object Handling (Create, Edit, Delete)](../foundations/best-practices/global-patterns/object-handling/manage-objects.md).

Business actions group

There are several options for **editing a table**:

- Edit a single row:\
  Place an icon-only *Edit* button at the end of the row. When users click it, trigger the edit event and switch the row to edit mode.
- Mass editing:\
  Allows users to simultaneously change multiple objects that share the same editable properties.\
  More information: [Mass Editing](../foundations/best-practices/global-patterns/object-handling/mass-editing.md)
- Edit the whole table:\
  To let users edit a whole table, use a text-only *Edit* button. When the user triggers the edit action, switch the table to edit mode. In edit mode, don't show the *Edit* button and add the finalizing actions *Save* and *Cancel* instead. Remove any actions that are meaningless in edit mode. Keep the view settings available.

Editing a single item

*Table in display mode with 'Edit' as the most important action*

*Table in edit mode*

**Modification actions**, such as *Copy* or *Paste*, are clipboard actions or actions that change the order or content in the table. The up and down arrows are for moving items, not for pagination, and are only available on trees. Add custom actions at the beginning or the end of the group.

Modification actions group

**Personalization** actions**,** such as *Sort* or *Filter*, change the arrangement and personalization of the table at the row level. The first set covers collapsing and expanding groups or rows. The rest are typical personalization actions, often shown as a single settings icon.

Add custom actions before the expand and collapse actions and before the settings actions.

Use the [table personalization dialog](table-personalization-dialog.md) or the [P13n Dialog](p13n-dialog-popup.md) for personalization actions.

For more information, see [Table Personalization](../foundations/best-practices/ui-elements/tables/overview-table-personalization.md).

Personalization group

Depending on the responsive behavior, some data can appear in the pop-in area. Users can switch between a reduced data set and the full data set using the *Show Less per Row / Show More per Row* [segmented button](segmented-button.md).

For more information, see [Smart Table](smart-table.md).

*'Show More per Row' function to show all data in the pop-in area*

*'Show Less per Row' function to reduce data in the pop-in area*

**Guideline:**

- Offer column settings when you need more columns than fit on a tablet screen (usually five) to cover about 80% of your main use cases. Before you add column settings, try reducing the number of columns, for example by using multiple lines per column or the pop‑in feature.
- Don't provide sorting, filtering, and grouping actions if you expect the table to have only a small number of entries (up to 20 in most cases).
- If filtering in a list report is a main use case, don't offer filtering on the table toolbar. Use the [filter bar](filter-bar.md) instead.
- When users reopen the app and [variant management](variant-management.md) isn't being used, show the table with the same column settings they last defined.

**Share** sends content to others. This can include sending content to another application or adding a tile to the home page.

Place the general *Share* action at the end of the group. Add custom actions only before it.

Share group

**Export** converts table contents into an external format, such as Microsoft Excel.

The common *Export* action must be placed at the end of the group. Add custom actions only before it.

Export group

**View actions**, such as the full screen action and the view switch, change the presentation of the entire table. Place the full screen action and the view switch at the end of the group. Add custom actions only before them.

To let users show the table in full screen, display the *Maximize* button. Let users exit full screen with the *Minimize* button.

View switches allow the user to switch between different [chart](chart.md) types and different controls for displaying items (for example [list](list-overview.md), [responsive table](responsive-table.md), [grid list](grid-list.md)).

Use a [segmented button](segmented-button.md) with icons and sort the options in order of importance. The currently used view is highlighted.

View actions group

**Guideline:**

Full Screen

- Use the *Maximize* and *Minimize* buttons only when truly needed.
- We recommend offering them in [object pages](../page-types/floorplans/object-page.md) that contain multiple grid tables in one tab.
- Don't use the *Maximize* and *Minimize* buttons:

  - In [list reports](../page-types/floorplans/list-report-floorplan-sap-fiori-element.md), [worklists](../page-types/floorplans/work-list.md), [analytical list pages,](../page-types/floorplans/analytical-list-page.md) and [initial pages](../page-types/floorplans/initial-page-floorplan.md).
  - For [responsive tables with a *More* button](responsive-table.md#load-items).
  - If the table is in a [dialog](dialog.md) or [popover](popover.md).

View Switch

- Provide the view switch when a [chart](chart.md) relies on subtle color differences or gradients. That lets users with visual impairments switch to the [table](../foundations/best-practices/ui-elements/tables/table-overview.md) view.
- Define the number of chart types and switches with care. Offer only chart types that meaningfully visualize the data and help users. Ideally, provide no more than three visualization types.

The **End** slot offers space to add additional custom actions, such as pagination.

## Related Links

#### Guidelines

**Components**\
[Button](button.md)

**Foundations**\
[Action Placement](../foundations/best-practices/global-patterns/action-placement.md)
