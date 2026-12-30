# Semantic Page Layout

The semantic page is a predefined layout for freestyle apps, enhancing the dynamic page with predefined header and footer elements, aligning with SAP Fiori Design Guidelines.

## Intro

The semantic page is recommended as the basic layout for freestyle applications. It builds on the basic functionality of the [dynamic page](dynamic-page-layout.md) and adds predefined content elements to the header toolbar (1) and footer toolbar (2), such as a title, global actions, and finalizing actions.

Using the semantic page significantly reduces the development effort for app teams, and ensures that the placement of the header and footer content conforms with the SAP Fiori Design Guidelines.

*Image: Semantic page*

## When to Use

### Use the semantic page if:

- You are building a freestyle application.
- You want to use a predefined layout to reduce development time.

### Do not use the semantic page if:

- You are planning to use [SAP Fiori elements](../../discover/frameworks/sap-fiori-elements/smart-templates.md), such as the [list report](../floorplans/list-report-floorplan-sap-fiori-element.md), [analytical list page](../floorplans/analytical-list-page.md), [overview page](../floorplans/overview-page.md), or [object page](../floorplans/object-page.md).
- You want to implement an [initial page](../floorplans/initial-page-floorplan.md) or [object page](../floorplans/object-page.md) floorplan.
- You only need to display a small amount of information. In this case, use a [dialog.](../../ui-elements/dialog-web-component.md) If you must use the dynamic page, use [letterboxing](letter-boxing.md) to mitigate the issue.

## Components

The semantic page is based on the structure of the [dynamic page](dynamic-page-layout.md#components). In short, the semantic page has the following elements:

1. [Header title](semantic-page.md#header-title)
2. [Header content](semantic-page.md#header-content)
3. [Page content](semantic-page.md#page-content), dependent on the use case
4. [Footer toolbar](semantic-page.md#footer-toolbar) with finalizing actions

The control’s semantics determine whether content specified in the control appears in the [header toolbar](../../ui-elements/header-toolbar.md) or [footer toolbar](../../ui-elements/footer-toolbar.md).

*Image: Semantic page structure*

### Header Title

*Image: Semantic page \- Header title example*

*Semantic page \- Header title example* *Mandatory Elements*

- **Title** (1): The title is located on the left-hand side of the header title bar and is always visible.

*Optional Elements*

- **Subtitle** (2): The subtitle is always below the title and is often used to summarize the most important information.
- **Breadcrumb** (3): Depending on the use case, you can add a [breadcrumb](../../ui-elements/breadcrumb.md) navigation.
- **Key information** (4): Key information is located in the middle area, and is left aligned. This can be text, mini facets, or KPI tags, for example.
- **Global actions toolbar** (5): The global actions toolbar for the entire floorplan is located on the right-hand side. Always use [buttons](../../ui-elements/button.md) for global actions, visualized either as text or icons. For more information, see [header toolbar](../../ui-elements/header-toolbar.md#business-actions).\
  Overflow menu: Actions move into the overflow from right to left. Icons are shown in the overflow menu with a corresponding text.
- **Layout actions** (6): These are actions like the *Close* or *Full Screen* / *Exit Full Screen* icons, which are mainly offered by the [flexible column layout](flexible-column-layout.md). Depending on the screen size, layout actions are placed either to the right of the global actions toolbar, separated by a divider line, or above the global actions.

For more information about the expandable and collapsible header and its features, see [dynamic page](dynamic-page-layout.md).

**Guideline:**

- Layout actions never move into the overflow and are always last in the [header toolbar](../../ui-elements/header-toolbar.md).
- Do not remove or disable actions within the header title when it is collapsed.

### Header Content

The *optional* header content is not defined in the semantic page and can be populated according to the use case.

### Page Content

Like the header content, the page content is also not specified by the semantic page. It is proportionally the largest area of the layout and can be populated according to the use case.

### Footer Toolbar

*Image: Semantic page \- Footer toolbar*

The [footer toolbar](../../ui-elements/footer-toolbar.md) is *optional* and contains the following components:

1. Message button (containing the [message popover](../../ui-elements/message-popover.md)) on the left-hand side
2. [Draft indicator](../../foundations/best-practices/global-patterns/object-handling/draft-handling.md) on the right-hand side, just before the finalizing actions
3. [Finalizing actions](../../foundations/best-practices/global-patterns/action-placement.md) on the right-hand side

## Behavior and Interaction

The interaction and guidelines for the [dynamic page](dynamic-page-layout.md#behavior-and-interaction) also apply for the semantic page. The actions in the semantic page and their order are predefined and follow the rules of the [action placement](../../foundations/best-practices/global-patterns/action-placement.md) concept. For more information about toolbars in general, see [toolbar overview](../../ui-elements/toolbar-overview.md).

### Initial Focus

When the semantic page is loaded, set the initial focus as follows:

- If the page is in display mode, set the focus on the first section.
- If the page is in edit mode, set the focus on the first empty mandatory field.
- If there are no mandatory fields in edit mode, set the focus on the first editable element or first action.

## Responsiveness

The semantic page offers considerable freedom and flexibility. It is designed to adapt automatically to small, medium, and large screen sizes. Next to that the responsive behavior depends on the behavior of the content being displayed.

The **title** (sap.m.Title) and **subtitle** (sap.m.Text) on the left truncate in collapsed mode to save vertical space and wrap in expanded mode to offer the full text. This behavior needs to come from the respective controls for the [title](../../ui-elements/title.md) and [subtitle](../../ui-elements/text.md). Overall, it is recommend not to show more than 2 lines of text in collapsed mode to avoid a disproportionate header height, especially on mobile devices, when no [summary line](dynamic-page-layout.md#summary-line) is used. This can either be a combined title and subtitle or a longer wrapping title. For more information, see [Wrapping and Truncation](../../foundations/interaction/wrapping-and-truncation.md).

**Key information** (middle area, left aligned) stays as long as possible before it moves into the overflow.

Global actions also stay as long as possible, but have a predefined width depending on the available space. If no key information is available, the title and global actions automatically get more space. The toolbar follows the standard [toolbar overflow](../../ui-elements/toolbar-overview.md) guidelines, and adds buttons to the overflow menu from right to left.

The combination of a semantic page within in a [flexible column layout](flexible-column-layout.md) and accompanying [layout actions](dynamic-page-layout.md#responsiveness) works as described for the [dynamic page](dynamic-page-layout.md#combining-the-dynamic-page-with-the-flexible-column-layout). The same applies for the [summary line](dynamic-page-layout.md#summary-line) and [letterboxing](letter-boxing.md).

## Top Tips

- Use always a [header title](semantic-page.md#header-title).
- Use the [header title](semantic-page.md#header-title) and [header content](semantic-page.md#header-content) to provide the most relevant information and actions for your use case.
- Do not remove or disable actions within the [header title](semantic-page.md#header-title) when it is collapsed.
- Make sure that the [layout actions](semantic-page.md#header-title) in the flexible column layout are displayed correctly and never get hidden in the overflow.
- Start your application in [expanded mode](dynamic-page-layout.md#starting-in-expanded-or-collapsed-mode) if users need further content or adjustment options to get started.
- Offer the [pinning feature](dynamic-page-layout.md#pinning-the-header-content) whenever users may need to fix the header content while scrolling through the page content.
- Activate the [summary line](dynamic-page-layout.md#summary-line) on smartphones to help users focus on the actual content of the page.

## Related Links

#### Guidelines

**Components**

- [Header Toolbar](../../ui-elements/header-toolbar.md)
- [Footer Toolbar](../../ui-elements/footer-toolbar.md)

**Layouts and Floorplans**

- [Dynamic Page](dynamic-page-layout.md)
- [Flexible Column Layout](flexible-column-layout.md)
- [Floorplan Overview](../floorplan-overview.md)

**SAP Fiori Elements**

- [SAP Fiori Elements](../../discover/frameworks/sap-fiori-elements/smart-templates.md)
- Integration of Classic SAP UIs (SAP Fiori Elements List Report)
