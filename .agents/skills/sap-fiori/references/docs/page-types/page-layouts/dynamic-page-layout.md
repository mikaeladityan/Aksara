# Dynamic Page Layout

The dynamic page in SAP Fiori offers a flexible layout with a collapsible header and optional footer toolbar, supporting various floor plans and use cases.

## Intro

The dynamic page is the foundation for all pages in SAP Fiori. It is a generic layout control designed to support various floorplans and use cases. As a result, the content of both the header and the page can vary. Depending on your use case, you can either use one of the [predefined floorplans](../floorplans/when-to-use-which-floorplan.md) or create your own layout.

One part of the dynamic page header (1) is collapsible, which helps users to focus on the actual page content (2), while ensuring that important header information and actions are readily available. The dynamic page also includes an optional footer toolbar (3) for closing or finalizing actions that impact the whole page.

All SAP Fiori floorplans use the dynamic page, or are visually aligned to look the same. For detailed guidance, see the corresponding floorplan articles.

The following floorplans use the dynamic page:

- [Analytical list page](../floorplans/analytical-list-page.md#basic-layout)
- [List report](../floorplans/list-report-floorplan-sap-fiori-element.md#components)
- [Overview page](../floorplans/overview-page.md#dynamic-page)
- [Wizard](../../ui-elements/wizard.md)
- [Worklist](../floorplans/work-list.md#components)

The following floorplans are using the dynamic page header:

- [Initial page](../floorplans/initial-page-floorplan.md#components)
- [Object page](../floorplans/object-page.md#components)

## When to Use

### Use the dynamic page if:

- You want to build a freestyle application that uses the foundation layout components for SAP Fiori pages, such as the [dynamic page header](dynamic-page-layout.md#dynamic-page-header) and the [footer toolbar](dynamic-page-layout.md#footer-toolbar). Also see the related [semantic page](semantic-page.md).
- You want to build a simple [object page](../floorplans/object-page.md) with only one section.
- You want to represent your application in full screen. Also the combination within the [flexible column layout](dynamic-page-layout.md) is possible.

### Do not use the dynamic page if:

- You are planning to use [SAP Fiori elements](../../discover/frameworks/sap-fiori-elements/smart-templates.md), such as the [list report](../floorplans/list-report-floorplan-sap-fiori-element.md), [analytical list page](../floorplans/analytical-list-page.md), [overview page](../floorplans/overview-page.md), or [object page](../floorplans/object-page.md). These floorplans already incorporate the dynamic page.
- You want to implement an [initial page](../floorplans/initial-page-floorplan.md) or an [object page](../floorplans/object-page.md) floorplan with complex content and several sections. These floorplans only use the dynamic page header.
- You only need to display a small amount of information. In this case, use a [dialog](../../ui-elements/dialog.md) instead. If you can’t avoid using the dynamic page, use [letterboxing](letter-boxing.md) to mitigate the issue.

### Dynamic Page vs. Semantic Page

The dynamic page is a skeleton structure that comes with empty content containers (page header, page content) and built-in responsive behavior.

This basic structure can be “filled” with content elements in three ways:

- **Automatically**: If you are using an [SAP Fiori element floorplan](../../discover/frameworks/sap-fiori-elements/smart-templates.md), the content of the dynamic page is provided out of the box.
- **Via the semantic page (recommended for freestyle apps)**: If you are creating a floorplan from scratch, you can use the [semantic page](semantic-page.md) (sap.f.semanticPage) to create a freestyle page. The semantic page is a separate control that comes with built-in logic for adding predefined content elements to the page, such as a title, global actions, and a footer toolbar. Using the semantic page significantly reduces the development effort for app teams, and ensures that the header and footer content is structured consistently.\
  Note that in this case, the app developer uses only the semantic page control (which already embeds the dynamic page), and not the dynamic page control itself.
- **Manually**: Technically, it’s possible to build the dynamic page from scratch. However, implementing the dynamic page manually is a significant development effort! Only consider this option in exceptional cases (for example, if you have special requirements for a freestyle app that cannot be implemented using the preconfigured semantic page control).

## Components

Like all layouts, the dynamic page is below the [shell bar](../../ui-elements/shell-bar.md) of the SAP Fiori launchpad, which is always at the very top. The dynamic page consists of the following areas:

1. [Dynamic page header](dynamic-page-layout.md#dynamic-page-header), comprising the header title (1a) and the expandable/collapsible header content (1b)
2. Title
3. Subtitle/summary
4. Key information / KPI
5. Global actions
6. [Header features](dynamic-page-layout.md#header-features) to expand/collapse (6a) and pin/unpin (6b) the header
7. Page content (differs depending on the use case and floorplan)
8. [Footer toolbar](dynamic-page-layout.md#footer-toolbar) with finalizing actions

### Dynamic Page Header

The dynamic [page header](page-header.md) contains the [header title](dynamic-page-layout.md#header-title) (mandatory) and the [header content](dynamic-page-layout.md#header-content) (optional).

#### Header Title

*Image: Dynamic page \- Header title example*

The header title bar (sap.f.DynamicPageTitle) always contains one of the following elements:

##### Mandatory Elements

- **Title** (1): The title is located on the left of the header title bar, and is always visible. The title can contain one of the following components:

  - [Title](../../ui-elements/title.md) (text)
  - [Link](../../ui-elements/link.md)
  - [Variant management](../../ui-elements/variant-management.md)
  - [Input field](../../foundations/best-practices/ui-elements/which-selection-control-to-use.md) (for the [initial page)](../floorplans/initial-page-floorplan.md)

##### Optional Elements

- **Subtitle/summary** (2)\
  Placement: Always below the title. The subtitle is often used to summarize the most important information in the collapsed header content. For example, if the header area contains a filter (as in a [list report](../floorplans/list-report-floorplan-sap-fiori-element.md), [analytical list page](../floorplans/analytical-list-page.md), or [overview page](../floorplans/overview-page.md)), the subtitle can be used to display the “Filtered By” information.
- **Breadcrumb** (3)\
  Placement: Above the title. Depending on the floorplan and use case, you can add [breadcrumb](../../ui-elements/breadcrumb.md) navigation. The breadcrumb is located above the header title, and is primarily used to display the hierarchy of subpages within an object page.\
  Note that in the [flexible column layout](flexible-column-layout.md), the breadcrumb is only available in full screen mode, and only if just one column is visible.
- **Key information** (4)\
  Placement: In the middle area, but left-aligned. Floorplans can also contain key information, such as text, mini facets, and KPI tags.\
  Note that currently, KPI tags are only used within the [analytical list page](../floorplans/analytical-list-page.md) and [worklist](../floorplans/work-list.md) floorplans.
- **Global actions** (5)\
  Placement: Global actions for the entire floorplan appear on the right-hand side of the header title bar. Always offer the actions as [buttons](../../ui-elements/button.md), visualized either as text or icons. For more information, see [Header Toolbar](../../ui-elements/header-toolbar.md#business-actions). In the collapsed mode, the header title offers the same actions as in the expanded mode and keeps them actionable.
- **Layout actions** (6)\
  Placement: Typical layout actions are the *Close*, *Full Screen*, or *Exit Full Screen* icons, which are mainly offered by the [flexible column layout](flexible-column-layout.md). Depending on the screen size, the layout actions are placed either on the very right of the global actions toolbar, separated by a divider line, or above the global actions (see more in the [Responsiveness](dynamic-page-layout.md#responsiveness) section). Note that the dynamic page only provides the area for the layout actions. The **navigation actions themselves are defined separately** (for example, using the [semantic page](semantic-page.md)).

**Guideline:**

- Do not remove or disable the actions within the global action toolbar when the header content is collapsed.
- In the [flexible column layout](flexible-column-layout.md), ensure that the icons for the *Close* or *Full Screen* / *Exit Full Screen* actions always stay on the very right. Their position then remains stable, even if other actions are added (such as the [paging buttons](../../ui-elements/header-toolbar.md#paging-layout) :icon-slim-arrow-up and :icon-slim-arrow-down). The *Close* and *Full Screen* / *Exit Full Screen* actions must never move into the overflow.

#### Header Content

*Image: Dynamic page \- Header content example*

The optional header content (sap.f.DynamicPageHeader) is located below the header title. You can place any components in the header content area (1) as long as they follow the guidelines for the respective floorplan.

When the dynamic page header collapses, the header content area is hidden. If there is no header content, the header content area is hidden automatically. In the latter case, the header title is not interactive ([snap on scroll](dynamic-page-layout.md#snap-on-scroll) or [snap on click](dynamic-page-layout.md#snap-on-click)) and there is no [expand/collapse header](dynamic-page-layout.md#clicking-the-expandcollapse-header-button) feature.

### Header Features

*Image: Dynamic page \- Header features*

The header features (3) allow users to control the visibility of [header content](dynamic-page-layout.md#header-content) using two icon buttons at bottom of the header content area:

1. [Expand/collapse header](dynamic-page-layout.md#clicking-the-expandcollapse-header-button): :icon-slim-arrow-down or:icon-slim-arrow-up
2. [Pin/unpin header content](dynamic-page-layout.md#pinning-the-header-content)::icon-pushpin-off

### Footer Toolbar

*Image: Dynamic page \- Footer toolbar*

The [footer toolbar](../../ui-elements/footer-toolbar.md) (sap.m.Toolbar) is an optional part of the dynamic page. You can use it to offer closing or finalizing actions.

### Combining the Dynamic Page with the Flexible Column Layout

The layout of the dynamic page is responsive and optimized for use within a [flexible column layout](flexible-column-layout.md). Each column (1, 2, 3\) can contain its own dynamic page with a different floorplan, depending on the use case.

*Image: Dynamic page inside the flexible column layout*

## Behavior and Interaction

### Initial Focus

The dynamic page itself doesn’t set an initial focus. The initial focus depends on the floorplan that is using the dynamic page and the specific app use case.

### Dynamic Page Header

The dynamic page header supports three optional interaction patterns that can be combined. To show more of the actual page content, the header content can collapse or expand using defined triggers ([snap on scroll](dynamic-page-layout.md#snap-on-scroll) and [snap on click](dynamic-page-layout.md#snap-on-click)). In addition, users can fix the header content while scrolling through the page content with the [pin feature](dynamic-page-layout.md#pinning-the-header-content). The combined usage of all three patterns is recommended and activated by default.

*Image: Dynamic page \- Snap on scroll*

*Image: Dynamic page \- Snap on click*

*Image: Dynamic page \- Pin/unpin*

#### Starting in Expanded or Collapsed Mode

By default, the header content is initially expanded. In certain cases, it can also make sense to deviate from the default and allow the header to appear in collapsed mode when initiating the app. However, the idea is to always expand the header content when the application starts without a query (and the content area is therefore empty).

#### Snap on Scroll

Scrolling is the typical trigger for collapsing the header content. When the user scrolls down the page, the header content scrolls away. The header title switches to collapsed mode and stays fixed. When the user scrolls up the page, the header content expands again.

Note that this interaction pattern works only in combination with an expandable/collapsible header content. It can be combined with [snap on click](dynamic-page-layout.md#snap-on-click), but does not have to be.

#### Snap on Click

The snap on click pattern is another way of expanding and collapsing the [header content](dynamic-page-layout.md#header-content). The user can collapse the header without scrolling, and expand it again even when it has been collapsed by scrolling down. Two interaction variants are offered, which always appear in combination: clicking the header title and clicking the *Expand Header / Collapse Header* icon button in the header features area.

Again, the interaction pattern works only in combination with expandable/collapsible header content. It can be combined with [snap on scroll](dynamic-page-layout.md#snap-on-scroll), but does not have to be.

##### Clicking the Header Title

The user can expand and collapse the header content by clicking anywhere on the header title bar that has no active elements (such as links or active buttons). When using a mouse, the cursor changes from an arrow to a hand to support the user’s interaction. In addition, a hover effect is visible on the header title and on the *Expand Header / Collapse Header* icon button in the header area. If the header is expanded and the user clicks the title bar, the header content collapses, and vice versa.

##### Clicking the Expand/Collapse Header Button

The expand/collapse header feature is a small icon button directly below the header, which is also used to expand or collapse the header content. When the pin is active, the expand/collapse header button is still available and overrules the pin. The icon buttons for expanding and collapsing the header are an alternative to [clicking on the header title bar](dynamic-page-layout.md#clicking-the-header-title), which might not have much clickable space. They also support [keyboard actions](dynamic-page-layout.md#keyboard-interaction).

#### Pinning the Header Content

Activating the pin feature keeps the header expanded while the user scrolls through the page content. This mode remains fixed until the user clicks the pin icon again or triggers [snap on click](dynamic-page-layout.md#snap-on-click). This feature is optional and can be switched off if it is not useful for your application.

The expand/collapse header button remains visible when the pin is activated. Clicking the *Collapse Header* icon overrules the pin, collapses the header, and switches the pin button off. Do not offer the pin feature for floorplans without scrollbars (see [special case](dynamic-page-layout.md#special-case-no-page-scrolling-possible) below), or if there is no header content.

In the smartphone version, the pin action is not provided, as the pinned header would take up too much screen real estate. The same applies whenever the dynamic page header would occupy more than 60% of the screen, regardless of the device type. Overruling the pin feature keeps the focus on the content.

Note that this interaction works only in combination with expandable/collapsible header content. The pin button is available as soon as [snap on scroll](dynamic-page-layout.md#snap-on-scroll) (or [snap on click](dynamic-page-layout.md#snap-on-click)) is activated.

#### Special Case: No Page Scrolling Possible

The following special case applies for pages containing desktop-centric tables, such as the [analytical table](../../ui-elements/analytical-table-alv.md), [grid table](../../ui-elements/grid-table.md), or [tree table](../../ui-elements/tree-table.md).

Because these tables use up all of the available screen space, there should not be a vertical scroll function, and hence no [snap on scroll](dynamic-page-layout.md#snap-on-scroll). In this special case, an explicit interaction via the expand/collapse header button is required to expand or collapse the content area. The [pin feature](dynamic-page-layout.md#pinning-the-header-content) is obsolete and is not provided.

This exceptional case also applies to chart containers that use up all the available screen space in a similar way to desktop-centric tables.

#### Keyboard Interaction

The dynamic page header expands automatically as soon as keyboard actions like tabbing or group jumps (F6) bring the content of the dynamic page header into focus.

The dynamic page header collapses as soon as the keyboard focus leaves the dynamic page header content area.

| Key(s) | Behavior |
|---|---|
| **Tab** | Move the focus to the dynamic page header / header title bar. The dynamic page header expands automatically. If the focus is inside the header content area, move the focus to the next UI element within the header.<br>If the focus is on the last UI element within the header content area (expand/collapse header feature), leave the header. Collapse the header content. |
| **Shift\+Tab** | See **Tab**, in reverse order. |
| **F6** | If the focus is before the header title bar, set the focus to the header title bar. Expand the header content. If the focus is within the header content, move the focus out of the header and collapse the header content. |
| **Shift\+F6** | See **F6**, in reverse order. |

## Responsiveness

The dynamic page offers considerable freedom and flexibility. In addition, the dynamic page header and the footer toolbar are designed to adapt automatically to small, medium, and large screen sizes.

The **title** (sap.m.Title) and **subtitle** (sap.m.Text) on the left truncate in collapsed mode to save vertical space, and wrap in expanded mode to offer the full text. This behavior needs to come from the respective controls for the [title](../../ui-elements/title.md) and [subtitle](../../ui-elements/text.md). Overall, we recommend showing a maximum of 2 lines of text in collapsed mode. This prevents a disproportionate header height, especially on mobile devices if no [summary line](dynamic-page-layout.md#summary-line) is used. The 2 lines can either be a combined title and subtitle, or a longer wrapping title. For more information, see [wrapping and truncating text](../../foundations/writing-and-wording/ux-writing/wrapping-and-truncating-text.md).

**Key information,** such as a **KPI** (middle area, left aligned), stays as long as possible before it moves into the overflow.

**Global actions** stay as long as possible. If there is no key information, the title and the global actions automatically get more space. The toolbar follows the standard [toolbar overflow](../../ui-elements/toolbar-overview.md) guidelines, and adds the available buttons to the overflow menu from right to left.

**Layout actions:** The dynamic page offers a specific area for layout actions, which reacts to the predefined breakpoint of 1280 px:

- Less than 1280 px: Navigation actions are placed in a separate row above the global actions.
- 1280 px or more: Navigation actions are placed to the right of the global actions on the same line.

This breakpoint corresponds to the page width and not to the window width. Therefore it doesn’t matter whether the page is used in the [flexible column layout](flexible-column-layout.md), on a desktop device, or on a mobile device.

[Letterboxing](letter-boxing.md) limits the width of the content area to 1280 px. This prevents the app content from becoming too “stretched” on wide screens, and optimizes readability. Letterboxing can be used together with the dynamic page if the use case requires it. However, most business apps offer so much content that the page is typically shown across the entire screen, without letterboxing.

#### Summary Line

To save vertical space on smartphones, you can opt to display a smaller summary line instead of the collapsed header. The header content scrolls away as soon as the user scrolls up the page. The header converts to a summary line, which shows only the [title](dynamic-page-layout.md#header-title) and an arrow icon button on the very right of the screen. Tapping the summary line also expands and collapses the whole header. The rest of the page stays in the same position.

**Guideline:**

Use the summary line to help users to focus on the page content.

*Image: Size S with summary line*

## Examples

The dynamic page is a generic control. The content of both the header and the page differs from floorplan to floorplan. Here are some examples showing the most frequently-used variants for each type of floorplan. For detailed guidance, see the corresponding floorplan guidelines ([analytical list page](../floorplans/analytical-list-page.md), [overview page](../floorplans/overview-page.md), [list report](../floorplans/list-report-floorplan-sap-fiori-element.md), [worklist](../floorplans/work-list.md), [initial page](../floorplans/initial-page-floorplan.md), [object page](../floorplans/object-page.md), [wizard](../../ui-elements/wizard.md)).

#### Floorplan Examples

*Image: Analytical List Page*

*Image: Overview Page \- Fixed Card Layout*

*Image: List Report \- Collapsed Filter Bar*

*Image: Worklist Floorplan \- Size XL*

*Image: Initial Page Floorplan*

*Image: Wizard Floorplan*

## Top Tips

- Always use a [header title](dynamic-page-layout.md#header-title) – either as a text or link, or by including variant management. For the [initial page floorplan](../floorplans/initial-page-floorplan.md), use an input field.
- Use the [header title](dynamic-page-layout.md#header-title) and [header content](dynamic-page-layout.md#header-content) to provide the most relevant information and actions for your use case.
- Only use KPI tags within the [analytical list page](../floorplans/analytical-list-page.md) and [worklist](../floorplans/work-list.md) floorplans.
- Do not remove or disable the [actions](dynamic-page-layout.md#header-title) within the global action toolbar when the header content is collapsed.
- Make sure that the [layout actions](dynamic-page-layout.md#header-title) in the flexible column layout are displayed correctly and never get hidden in the overflow.
- Start your application in [expanded mode](dynamic-page-layout.md#starting-in-expanded-or-collapsed-mode) if users need further content or adjustment options to get started.
- Offer the [pin feature](dynamic-page-layout.md#pinning-the-header-content) whenever users may need to fix the header content while scrolling through the page content.
- Activate the [summary line](dynamic-page-layout.md#summary-line) on smartphones to help users focus on the page content.

## Related Links

#### Guidelines

**Components**

- [Footer Toolbar](../../ui-elements/footer-toolbar.md)

**Layouts and Floorplans**

- [Page Header](page-header.md)
- [Floorplan Overview](../floorplan-overview.md)
- [Semantic Page](semantic-page.md)
- [Flexible Column Layout](flexible-column-layout.md)

**SAP Fiori Elements**

- [SAP Fiori Elements](../../discover/frameworks/sap-fiori-elements/smart-templates.md)
- Integration of Classic SAP UIs (SAP Fiori Elements List Report)
