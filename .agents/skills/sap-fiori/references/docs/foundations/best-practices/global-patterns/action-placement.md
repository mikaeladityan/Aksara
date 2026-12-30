# Action Placement

## Intro

Actions trigger functions, such as saving or deleting a business object. They can also trigger navigation to a different screen, where the action can be executed, detailed out, or further reviewed. Actions are displayed as [buttons](../../../ui-elements/button.md).

Place actions **close to the information** they act upon. For example, actions related to a business object go to the top of the page, next to the title that identifies the object. Actions related to the task workflow go to the bottom of the page and can be carried out after working through the page content.

To make actions easier to organize and find, they are often placed in **toolbars**. Depending on the content affected by the action, different [toolbars](action-placement.md#components) are available. Within toolbars, some actions are usually more important than others. By [ordering](action-placement.md#action-order-in-header-toolbar) the actions and applying different [styles](action-placement.md#style), you can set the right focus.

You can also place actions inline as part of the content. For example, an action can be positioned next to a field within a form, or within a table row.

Actions must be clearly differentiated from pure navigation. Navigation functions are usually located on the left side, such as *Home* or breadcrumbs, whereas actions in toolbars are right-aligned.

## Components

The following toolbars are available:

*Image: Toolbars*

1. **[Shell-level toolbar](../../../ui-elements/shell-bar.md):** Contains actions that affect all applications or the entire user environment.
2. **Page-level toolbars:** Contain actions that affect the entire page or that are related to the entity represented by the page, such as a business object, report, or process. Page-level toolbars remain constant and do not depend on selections or interactions within the page. Toolbars at page level are optional. If no actions are available, they are not shown. If toolbars are available, they are always visible and maintain their position when the user scrolls. The following page-level toolbars are available:\
   a) [Header toolbar](action-placement.md#header-toolbar)\
   b) [Footer toolbar](action-placement.md#footer-toolbar)
3. **[Content-level toolbars](action-placement.md#content-level-toolbars)**: Contain local actions that affect the content in a section of the screen, specifically table and chart toolbars.

Actions can also be placed in table rows and next to fields in forms. See [Actions in Table Rows and Forms](action-placement.md).

### Header Toolbar

The header toolbar contains global actions that apply to the entity shown on the page. Examples of global actions are *Edit* or *Delete*. The header toolbar can also include global actions that relate to the page as an interface element. These can include actions for switching a page view, maximizing or minimizing the page, bookmarking the page, or leaving a comment.

The actions in the header toolbar must always be visible, independent of the scrolling position on the screen (“sticky” behavior). If there is not enough space to show all actions, they are successively moved to an [overflow menu](../../../ui-elements/toolbar-overview.md#overflow-generic), depending on their priority.

| **Design Rationale** |
|---|
| Placing the header toolbar in line with the title establishes a clear connection between the entity represented in the page and the action relating to that entity. Positioning actions next to the title indicates that they are both on the same hierarchy level. This also supports the overall SAP Fiori design paradigm of showing content on the left side of the screen and actions on the right. |

*Image: Header toolbar*

#### Guidelines for the Header Toolbar

**Guideline:**

- Right-align actions.
- Group actions with a common purpose and arrange these action groups in the following order, from left to right:\
  1\. Business actions (such as *Edit*, *Delete*)\
  2\. Manage content (such as *Filter*)\
  3\. Manage layout (such as full screen switch)\
  4\. Generic actions (such as *Share*)\
  Arrange actions within a group according to their importance, from left to right.
- Emphasize the most important action (primary action). Show only one primary action for the entire page (across both header and footer toolbars). Place the primary action on the very left, even if the action belongs to a group further to the right. If both header and footer toolbars are available, the footer is usually more in focus than the header and shows the primary action.
- In general, always place workflow actions (such as *Save* or *Post*) in the footer toolbar. Do **not** place them in header toolbar. Only place workflow actions in the header in exceptional cases, and only if very few actions are needed. In this case, place them first.

#### Header Toolbar – Example

*Image: Header toolbar in an object page*

#### Header Toolbar – Examples of Action Placement

*Image: Examples of header toolbar actions*

### Footer Toolbar

The footer toolbar contains actions related to the user’s task workflow. These actions represent steps in a process. This can be something the user wants to accomplish (such as *Save* a form), or actions to finalize a business process (such as *Post* a goods receipt or *Accept*/*Decline* a leave request).

The footer toolbar can also include alternative paths (such as *Return* goods) and actions that allow the user to back out of the workflow without saving (such as *Cancel*).

We call these actions “workflow actions” or “finalizing actions”.

#### Design Rationale

Placing the footer toolbar at the end of the page supports the logical interaction flow. The user first reviews the contents or fills in the information required, and then finalizes processing for the screen. Locating the actions within the footer toolbar to the right of the page ensures that all actions are clearly separated from the content and can be found by scanning the right-hand side of the page.

*Image: Footer toolbar*

#### Guidelines for the Footer Toolbar

**Guideline:**

- Right-align actions.
- Place actions in the following order, from left to right:\
  1\. Forward path (such as *Post*). You can also use semantic actions to express positive and negative alternatives (such as *Accept* and *Reject*).\
  2\. Alternative path (optional). These actions appear as secondary actions.\
  3\. Negative path. These are actions that navigate away from the current page without triggering any changes (such as *Cancel* or *Close*).
- Emphasize the most important action ([primary action](action-placement.md)). In the footer toolbar, this is usually the forward path action. Show only one primary action for the entire page (across both header and footer toolbars). If both toolbars are available, the footer is usually more in focus than the header and shows the primary action.

#### Footer Toolbar – Examples of Action Placement

*Image: Examples of actions in the footer toolbar (including primary, secondary and negative path actions)*

### Content-Level Toolbars

Content toolbars contain actions related to a specific section of the screen. They are used in tables and charts.

#### Table Toolbar

Use the table toolbar for local actions, such as:

- Adding a new item to a table
- Editing or deleting selected items in a table
- Switching the table to edit mode
- Controlling the table settings, such as filtering or sorting

For more information, see [Table Toolbar](../../../ui-elements/table-bar.md).

#### Chart Toolbar

Use the chart toolbar for local actions such as:

- Switching the chart perspective
- Switching between chart and table views, or between different chart types
- Standard actions such as legend toggle, the personalization menu, and full screen mode
- App-specific business actions

For more information and examples, see [Chart Toolbar](../../../ui-elements/chart-toolbar.md#components).

*Image: Actions in a table toolbar*

### Actions in Forms and Table Rows

Actions can also be placed inline as part of the content, either next to a field within a form or within a table row.

#### Actions in Forms

If an action affects a single field within a form, place the action next to the field.

#### Actions in Table Rows

If an action affects only a single line or single field of a table, place the action in the table row.

Some row actions can be set using **table properties.** These actions include:

- Navigating to a detailed view of an item
- Deleting an item
- Editing an item

All the above actions are shown as icons, and are positioned on the right-hand side of the table.

*Table row with navigation and 'Delete' actions*

If you want to add your own **freely defined actions**, apply the following guidelines:

- Only place an action in the table row if there is a substantial use case.
- Offer only one action per row (the most important).
- Place the action close to the data it affects.

For more information about actions in table rows, see:

- [Responsive Table – Actions](../../../ui-elements/responsive-table.md#actions)
- [Grid Table](../../../ui-elements/grid-table.md)
- [Tree Table](../../../ui-elements/tree-table.md#line-item)
- [Analytical Table](../../../ui-elements/analytical-table-alv.md)

*Image: Table row with freely-defined action*

## Action Types

Actions can be classified by their importance in a given business context. To reflect the importance, the visual styles differ.

### Page-Level Toolbars

The following action types are defined for header and footer toolbars:

| **Type** | **What you need to know** | **Examples** | **Style** |
|---|---|---|---|
| Primary | • Most important action<br>• Needs to stand out on the page<br>• Needed to move the workflow forward | *Edit*<br>*Save*<br>*Submit* |  |
| Semantic | • Alternative to a primary action<br>• Usually come in pairs with a positive and a negative value<br>• Exception: If a single primary action has a strong semantic meaning (such as *Delete*), this might be emphasized using the semantic action. | *Approve* and *Reject*<br>*Accept* and *Decline* |  |
| Secondary | • All actions that are not primary or negative path actions<br>• Do not stand out on the page<br>• Might be collapsed in menus | *Copy* |  |
| Negative Path | • Navigates away from the current page without executing an action<br>• Usually one negative path action only | *Cancel*<br>*Close* (for modal dialogs) |  |

Note that the example actions above don’t automatically belong to a specific type. The use case and context of the page determines whether an action is most important or less important to the user.

See also: [Button – Header and Footer Toolbars](../../../ui-elements/button.md)

### Content-Level Toolbars

The following action types are defined for content toolbars:

| **Type** | **What you need to know** | **Examples** | **Style** |
|---|---|---|---|
| Primary | • Most important action<br>• **Caution**: Usually, the primary action is positioned in the header or footer toolbar.<br>• If a page already has a primary action in the header or footer toolbar, but you<br>also need to highlight the most important action in a content toolbar, use the ghost styling for this action. | *Edit* |  |
| Secondary | • All other actions<br>• Might be collapsed in menus | *Copy* |  |
| Negative Path | • Used in edit mode<br>• Usually one negative path action only | *Cancel* |  |

See also: [Button – Content Toolbars](../../../ui-elements/button.md)

## Action Groups

In the header and footer toolbar, actions are grouped as follows, based on their purpose in the business context:

| Action Group | What you need to know | Examples |
|---|---|---|
| Workflow<br>(also known as “finalizing actions”) | • Are related to the user’s task workflow (such as editing a form or a wizard)<br>• Represent steps in a process<br>• May include positive, negative or alternative paths that allow users to back out without changes or move forward with their changes saved<br>• The positive action is usually the primary action<br>• Typically trigger a page transition (for example, switching the mode from edit to display, or navigating away from the page) | Positive path:<br>*Save, Submit, Accept* and *Reject* Alternative path:<br>*Forward, Return* Negative (escape) path:<br>*Cancel, Close* |
| Business | • Trigger a task related to the object being viewed<br>• May be specific to the app, or more general tasks | Specific:<br>*Add, Copy*<br>General: *Edit, Delete* |
| Manage Content | • Affect what information is displayed in the content<br>• Do not affect the overall UI layout | *Filter* |
| Manage Layout | • Change how the overall page is displayed | View panel in full page<br>Close panel (not used on standalone pages) |
| Generic | • Are part of a general framework rather than a specific workflow | *Share* |

## Examples

*Image: List report with header toolbar and table toolbar*

*Image: Object page with header toolbar and table section with table toolbar*

*Image: Analytical list page with header toolbar, chart toolbar, and table toolbar*

*Image: Wizard floorplan with inline action 'Next Step'*

## Top Tips

### General

- Place actions as close as possible to the content they affect – usually in a toolbar or, if needed, directly in a form or table row.
- In toolbars, always **right-align**.

### Action Order in Header Toolbar

Use the following order:

1. Business actions (such as *Edit*, *Delete*)
2. Manage content (such as *Filter*)
3. Manage layout (such as viewing a panel in full screen mode)
4. Generic (such as *Share*)

Recommended: Always place the action that is **most important** for your business context **on the very left**, even if the action belongs to a group further to the right.

### Action Order in Footer Toolbar

Use the following order:

1. Primary workflow/finalizing action leftmost (such as *Post*)
2. Secondary actions (such as *Return*)
3. Negative path actions (such as *Cancel*)

### Primary Action (Emphasized)

- Use only **one** primary action per page.
- Show a primary action **or** a semantic action, but never both.

### Style

- To help the user quickly identify primary, secondary, and negative path actions, apply the correct visual styles.\
  For more information, see [Action Types](action-placement.md#action-types).

## Related Links

Enable / disable / hide actions: [UI Element States](../ui-elements/ui-element-states.md)

Buttons:

- When to use text buttons or icon buttons: [Button – Components](../../../ui-elements/button.md)
- Guidelines for text and icon buttons: [Button – Guidelines](../../../ui-elements/button.md)
- Word choice for action names [UI Text Guidelines for SAP Fiori](../../writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md#word-choice)

Toolbars:

- [Toolbar Overview](../../../ui-elements/toolbar-overview.md)
- [Footer Toolbar](../../../ui-elements/footer-toolbar.md)
- [Table Toolbar](../../../ui-elements/table-bar.md)
- [Chart Toolbar](../../../ui-elements/chart.md)
- [Header Toolbar](../../../ui-elements/header-toolbar.md)
