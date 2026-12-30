# Worklist Floorplan

This article explains worklists, which help users manage and process items, offering variants like simple lists, tabbed lists, and KPI-tagged lists for different needs.

**Info:**

This floorplan is available with [SAP Fiori Elements](../../discover/frameworks/sap-fiori-elements/smart-templates.md).

For information on the default settings and other options for the SAP Fiori element implementation, see [Worklist](../../discover/frameworks/sap-fiori-elements/list-report/worklist-sap-fiori-elements.md) in the *SAP Fiori Elements* section.

## Intro

A worklist displays a collection of items a user needs to process. Working through the list usually involves reviewing details of the items and taking action. In most cases, the user has to either complete a work item or delegate it.

The worklist is a versatile floorplan that offers three main variants: a simple worklist (plain page with a table), a worklist with tabs, and a worklist with one or more KPI tags. These variants are based on different user needs and use cases. For more details, see the options under [Components](work-list.md#components).

*Image: Simple worklist*

*Image: Worklist with tabs*

*Image: Worklist with KPI*

## When to Use

### Use the worklist floorplan if:

- Users have numerous work items and need to decide which ones to process first.
- You want to give users a direct entry point for taking action on work items.
- Users need to work with multiple views of the same content (for example, items that are “Open”, “In Process”, or “Completed”). You want to offer tabs for switching between views.

### Do not use the worklist floorplan if:

- The items you are showing are not work items.
- You want to show large item lists, or combine different data visualizations (charts or tables). In this case, use the [list report floorplan](list-report-floorplan-sap-fiori-element.md) instead.
- Users need to find and act on relevant items from within a large set of items by searching, filtering, sorting, and grouping. Use the list report floorplan instead.

## Components

The worklist floorplan is based on the [dynamic page](../page-layouts/dynamic-page-layout.md#components) layout and is divided into a header and the page content. The header has a [header title](../page-layouts/dynamic-page-layout.md#header-title), but no header content. As a result, the [expand/collapse](../page-layouts/dynamic-page-layout.md) and [pin](../page-layouts/dynamic-page-layout.md#pinning-the-header-content) features are not needed.

The worklist consists of the following areas:

1. The **header title** containing:

   - 1a – A [variant](work-list.md#variant-management) or a [title](../../ui-elements/title.md) for the whole page (mandatory)
   - 1b – One or more [key performance indicators (KPI)](work-list.md#key-performance-indicator-kpi) (optional)
   - 1c – The [header toolbar](work-list.md#header-toolbar-global-actions) with global actions (mandatory)
2. The **content area** displaying:

   - 2a – The [tab bar](work-list.md#tab-bar) (optional)
   - 2b – A [table](work-list.md#table) (mandatory)
3. A **[footer toolbar](work-list.md#footer-toolbar)** (optional) including:

   - 3a – The [message popover](../../ui-elements/message-popover.md)
   - 3b – [Finalizing actions](work-list.md)

### Header Title

#### Variant Management

[Variant management](../../ui-elements/variant-management.md) is optional. If used, apply it to the whole page. Use the variants to save and restore all settings, including selected [tabs](../../ui-elements/icontabbar.md), all [tables](../../foundations/best-practices/ui-elements/tables/table-overview.md), and all personalization settings.

If variant management is not needed, just show a [title](../../ui-elements/title.md) that describes the view.

#### Key performance indicator/ KPI

The [key performance indicator](../../ui-elements/generic-tag.md) (KPI) allows users to track the impact of their actions while processing the worklist. You can display one or more KPIs within the KPI container next to the page title to show the [status/criticality](../../ui-elements/generic-tag.md) of the tag.

#### Header Toolbar (Global Actions)

Use the header toolbar for global actions, such as *Share*. Do not place actions that finalize the current process (“finalizing actions”) on the [header toolbar](../../ui-elements/header-toolbar.md) of the header title, even if they affect the entire page.

For more information, see [Global Actions](work-list.md).

### Content Area

#### Tab Bar

The tab bar is part of the page content container, and must be sticky.

In the worklist, the [icon tab bar](../../ui-elements/icontabbar.md) works as a filter on the content below. It enables users to call up work items in specific categories. This can help users to identify critical items more easily. Different tabs show different perspectives on the same dataset.

**Guideline:**

- Display the number of items shown in the [table](../../foundations/best-practices/ui-elements/tables/table-overview.md) on each tab (sap.m.IconTabFilter, property: count).
- Only use icons if you need to display [semantic colors](../../ui-elements/icontabbar.md) on the icon tab bar. You can offer visual orientation by applying semantic colors to the icons for the different categories (for example, red for the *Error* tab).
- Bear in mind that each tab in an [icon tab bar](../../ui-elements/icontabbar.md) contains its own [table toolbar](work-list.md#table-toolbar).

#### Table Toolbar

Display at least a table [title](../../ui-elements/title.md) (ideally with an item count) and, if needed, icon-only [buttons](../../ui-elements/button.md) for sorting, grouping, and column settings. For filter, sort, and group, show a [view settings dialog](../../ui-elements/view-settings-dialog.md) with only the corresponding features enabled. For column settings, show the [table personalization dialog](../../ui-elements/table-personalization-dialog.md). If you need more extensive functionality (for example, grouping or sorting on several levels, tables with more than 20 columns), use the [P13n-Dialog](../../ui-elements/p13n-dialog-popup.md) with just the corresponding feature enabled.

#### Table

In general, you can use any kind of table and list for the worklist floorplan in the content area.

If there are no items to display, use the “no data text” for the corresponding [table](../../foundations/best-practices/ui-elements/tables/table-overview.md). Explain why the table is empty, and what the user needs to do to display items. For more information and examples see: [“No data” texts](../../foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md#no-data-texts).

The most basic version of the worklist is the simple worklist: a plain page with a table.

*Image: Simple worklist without tabs*

### Footer Toolbar

The footer toolbar is an optional component of the worklist floorplan. Only use it if finalizing actions for the whole page and/or the [message popover](../../ui-elements/message-popover.md) are required. Keep in mind that the footer toolbar is only visible in edit mode. For more information, see the guidelines for the [footer toolbar](../../ui-elements/footer-toolbar.md).

**Guideline:**

Follow the standard naming conventions for all objects, the object name, action buttons, and the title in the shell bar. For more information, see:

- [Object Handling (Create, Edit, Delete)](../../foundations/best-practices/global-patterns/object-handling/manage-objects.md#naming-guidelines)
- [Launchpad Shell Bar](../../ui-elements/shell-bar.md)

## Behavior and Interaction

### Initial Focus

When the worklist is loaded, set the initial focus as follows:

- If the worklist contains only a table, set the focus on the first line item of the table.
- If the worklist contains an icon tab bar, set the focus on the first tab.

### Sticky Behavior

The tab bar, table toolbar, and column headers must all be “sticky”. This means that they stay fixed at the top when the user scrolls down the page.

### Table Navigation

The worklist floorplan supports three types of navigation at item level:

- **Line item navigation**: If applicable, allow navigation to a detail view (usually an [object page](object-page.md)) at line item level. Show a navigation indicator (chevron icon) for each line item that provides a detail view. In a [list](../../ui-elements/list-overview.md), [tree](../../ui-elements/tree.md), or [responsive table](../../ui-elements/responsive-table.md), clicking the line item triggers the navigation. In a [grid table](../../ui-elements/grid-table.md), [analytical table](../../ui-elements/analytical-table-alv.md), or [tree table](../../ui-elements/tree-table.md), clicking the navigation indicator triggers the navigation. Another option is to use a [link](../../ui-elements/link.md) as the identifier for the line item. This link triggers the navigation. Use it only if the navigation indicator points to a different target.
- **Drilldown navigation**: If a line item contains aggregated data, allow navigation to a view that contains details for the aggregated amount. This is usually a list report. Use a [link](../../ui-elements/link.md) to display the aggregated amount. If the [table](../../foundations/best-practices/ui-elements/tables/table-overview.md) contains many columns with links, use the link options to provide different levels of highlighting. In [charts](../../ui-elements/chart.md), offer the drilldown navigation link in the popover for the chart element, and navigate to the corresponding list report to show the details.
- **Cross navigation**: If a line item contains a cross-reference to another entity, such as a person or business object, use a [link](../../ui-elements/link.md) to display the corresponding data point in the [table](../../foundations/best-practices/ui-elements/tables/overview-table-personalization.md). Triggering the link opens a [quick view](../../ui-elements/quickview.md).

### Actions

*Image: Action placement in the worklist*

The worklist offers four locations for actions:

1. Global actions in the header toolbar
2. Table actions in the table toolbar
3. Line item actions
4. Finalizing actions in the footer toolbar

**Guideline:**

- Hide actions that cannot be used. This can be the case if the user has no authorization or the line item has the wrong state.
- To save space, group similar actions using a [menu button](../../ui-elements/button.md). For example:

  - *Release* and *Release with Conditions*
  - *Add Contact* and *Replace Contact*
  - *Edit Account* and *Edit Title*
- If there is not enough space to show all actions, they are moved to an [overflow menu](../../ui-elements/toolbar-overview.md#overflow-generic), depending on their priority. For more information, see [Action Placement](../../foundations/best-practices/global-patterns/action-placement.md#components).

#### 1\. Global Actions

Place actions that affect the entire page in the header title within the header toolbar. Examples of global actions are *Edit*, *Delete,* or *Share*.\
Actions in the header toolbar are always right-aligned. Emphasize the most important action and place it on the very left.

For more information, see [Header Toolbar](../../ui-elements/header-toolbar.md).

#### 2\. Table Actions

Place actions that affect the content of a [table](../../foundations/best-practices/ui-elements/tables/table-overview.md) in the [table toolbar](../../ui-elements/table-bar.md).

##### When to Enable, Disable, or Hide Actions

Indicate whether an action is available. Some actions are always available, such as *Create* for new objects. Other actions are only relevant if items have been selected. For example, *Edit* at item level, *Remove*, object-specific actions, or actions that change the status of an item.

**Enable** the following actions:

- All *Add/Create* actions, unless the user needs to specify where in the table the new item should be added.
- *Edit* actions that switch the entire table to edit mode (independent of the selected items).\
  If the user triggers the *Edit* button, replace it with *Save* and *Cancel* buttons (see [Editing the Whole Table](../../ui-elements/table-bar.md)).
- Item-dependent actions that can be applied to some or all of the selected items.

**Disable** the following actions:

- Item-dependent actions (such as *Delete*) when no items or only unsuitable items have been selected .
- *Add/Create* actions where the user needs to specify the insert position in the table, but either no item has been selected, or more than one item has been selected.

For more information, see [UI Element States – Control States](../../foundations/best-practices/ui-elements/ui-element-states.md#control-states).

**Partial Processing**

Allow the user to apply the changes to as many of the selected items as possible.

If an action can’t be applied to all selected items, show a warning message **before** executing the action:

- Indicate the number of selected items that can’t be processed (out of the total number of selected items).
- Give a reason why the action can’t be applied to these items.
- Let the user choose whether to apply the action to the remaining items anyway or cancel the action.

[See an example here](../../ui-elements/table-bar.md).

Note: In some scenarios, you might not be able to identify whether an action can be applied to all selected items before executing it. If the system is unable to apply the action to all items, show a message after executing the action.

##### Sort, Group, Personalization

Decide if you need to provide sorting, grouping or personalization for your use case. If you offer more than one of these actions, offer them as single actions. We recommend keeping them in the following order: *[Sort, Group](../../ui-elements/table-bar.md), [Personalization](../../ui-elements/table-bar.md).*

For more information on table and chart actions, see:

- [Table Toolbar](../../ui-elements/table-bar.md)
- [Chart Toolbar](../../ui-elements/chart-toolbar.md)
- [Object Handling (Create, Edit, Delete)](../../foundations/best-practices/global-patterns/object-handling/manage-objects.md)

#### 3\. Line Item Actions

In rare cases, actions that affect a single item can be placed directly inside the line item. Use this option only for specific, frequently-used tasks. If the same action can also be applied to several items at once, you can also place it on the [table toolbar](../../ui-elements/table-bar.md). However, if you do so, reconsider whether you really need to offer the action at line item level. For more information, see [Actions in Table Rows](../../foundations/best-practices/global-patterns/action-placement.md#actions-in-table-rows).

Examples of line item actions include: *Start/Stop* (a batch job), *Approve* (an item) or *Assign* (an item).

Do not disable line item actions. If an action can’t be used, hide it.

#### 4\. Finalizing Actions

Place actions that trigger the end of a process and affect the entire page in the [footer toolbar](../../ui-elements/footer-toolbar.md). Examples of finalizing actions include *Save*, *Cancel,* and *Submit*.

Bear in mind that even if you are using the [icon tab bar](../../ui-elements/icontabbar.md), there is only one footer toolbar for all tabs.

**Guideline:**

Often, users will need more information before they can take action. If this is the case, offer navigation to the work item details, and show all the relevant actions in the detail screen. Once the user has completed the task, the app should:

- Return the user to the worklist
- Remove the processed item from the list, or move it to a “completed” section
- Confirm the user’s action with a [message toast](../../ui-elements/message-toast.md)

## Responsiveness

The [Grid table](../../ui-elements/grid-table.md), [analytical table](../../ui-elements/analytical-table-alv.md), and [tree table](../../ui-elements/tree-table.md) are supported on **desktop and tablet devices only** so you cannot use them for mobile use cases. Instead, for these cases, take an [adaptive approach](../../discover/sap-design-system/vision-and-mission/responsiveness-adaptiveness.md):

- Create a new Fiori application with reduced complexity, not an exact match of the desktop application.
- With the new application, address the most important use cases for users in a mobile context. The responsive controls ([responsive table](../../ui-elements/responsive-table.md), [list](../../ui-elements/list-overview.md) or [tree](../../ui-elements/tree.md),) or a relevant control for your use case (for example a [chart](../../ui-elements/chart.md) or the [category navigation](../../ui-elements/responsive-table/category-navigation.md) pattern) may suffice.

For more details, see the respective guideline articles.

*Image: Worklist floorplan \- Size L/XL*

*Image: Worklist floorplan \- Size M*

*Image: Worklist floorplan \- Size S*

## Examples

*Image: Worklist floorplan \- Size L/XL*

*Image: Worklist floorplan \- Size M*

*Image: Worklist floorplan \- Size S*

## Top Tips

### General

- Decide whether the worklist or the list report is the right floorplan for your needs: The focus of the worklist floorplan is on processing items. This differs from the [list report floorplan](list-report-floorplan-sap-fiori-element.md), which focuses on finding and acting on relevant items from a large dataset.
- Choose one of the three basic worklist variants, based on your use case and the user’s needs.

### Header

- Always display a title or offer variant management.

### Content

- Responsive table is the only fully responsive table. Analytical table, tree table and grid table are not fully responsive. They are available only for desktops and tablets, so you will need to take an adaptive approach by offering an additional UI for smartphones.
- In the table toolbar, display at least a table [title](../../ui-elements/title.md) (ideally with an item count). If needed, offer icon-only [buttons](../../ui-elements/button.md) for sorting, grouping, and column settings.
- The tab bar, table toolbar, and column headers of all table types must all be [sticky](work-list.md#sticky-behavior).

### Footer Toolbar

- If you are using the icon tab bar, remember that there is only one [footer toolbar](../../ui-elements/footer-toolbar.md) for all tabs.
- Only use the footer toolbar if finalizing actions for the whole page and/or the [message popover](../../ui-elements/message-popover.md) are available.

## Related Links

Elements and Controls

[Dynamic Page Layout](../page-layouts/dynamic-page-layout.md)
