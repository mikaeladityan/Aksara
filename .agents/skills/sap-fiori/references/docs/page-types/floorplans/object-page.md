# Object Page Floorplan

The object page floorplan is used to display and categorize all relevant information about an object. Categorized content can be accessed quickly using anchor or tab navigation, and users can switch from display to edit mode to change the content. To create a new object, users can switch to create mode. The object page floorplan comes with a flexible, responsive layout and a dynamic page header that can be adapted to display simple and complex business objects. This allows you to adjust the layout to a wide range of use cases.

**Info:**

This floorplan is available with SAP Fiori elements.

For information on the default settings and other options for the SAP Fiori element implementation, see the topics for the object page [overview](../../discover/frameworks/sap-fiori-elements/object-page/object-page-overview-sap-fiori-elements.md), [header](../../discover/frameworks/sap-fiori-elements/object-page/object-page-header-sap-fiori-elements.md), [content area](../../discover/frameworks/sap-fiori-elements/object-page/object-page-content-area-sap-fiori-elements.md), and [footer bar](../../discover/frameworks/sap-fiori-elements/object-page/object-page-footer-bar-sap-fiori-elements.md) in the *SAP Fiori Elements Framework* section.

To explore the design capabilities of SAP Fiori elements for OData V4 and experiment with their behavior, see Object Page in the SAP Fiori development portal.

## Intro

The object page floorplan is used to display and categorize all relevant information about an object. Categorized content can be accessed quickly using anchor or tab navigation, and users can switch from display to edit mode to change the content. To create a new object, users can switch to create mode.

The object page floorplan comes with a flexible, responsive layout and a [dynamic page header](../page-layouts/dynamic-page-layout.md) that can be adapted to display simple and complex business objects. This allows you to adjust the layout to a wide range of use cases.

*Image: Object page floorplan*

**Warning:**

- Always build the object page using the **dynamic page header** and not the former object page header. Using the old object page header creates issues that can’t be fixed retrospectively. Using the dynamic header will also ensure consistency across all floorplans and provide greater flexibility. For details, see the [Header](object-page.md) section below.
- **Do not use the current implementation of the “page variant” feature** in SAP Fiori elements. This feature is technically available for object pages, but we are still working on the final design.

## When to Use

### Use the object page floorplan if:

- Users need to display, create, or edit an object.
- Users need to get an overview of an object and interact with different parts of the object.
- You need to structure your content into **different sections**.
- You have a page with one section and editable header content.

| **Do not use the object page floorplan if:** | **Use instead:** |
|---|---|
| • Users need to edit several items at the same time.<br>• Users need to find relevant items without knowing the exact item details. | List report floorplan |
| • Users need to be guided through a series of steps when a new object is created.<br>• The creation process for a new object is not linear, but can have different paths, depending on the information selected. | Wizard floorplan |
| • Users need to find one specific item, where the item or an identifying data point is known to the user (such as a code identified by a scanner). | Initial page floorplan |
| • Users need a way to analyze data step by step from different perspectives. They need to drill down to investigate a root cause and act on transactional content within one page.<br>• Users need to interact with interdependent chart and table views (rather than using charts for visualization only). | Analytical list page |
| • Your content can be shown in just **one section** and you don’t have editable header content. | Dynamic Page Layout page |

## Components

The object page consists of the following elements:

- Dynamic page header (mandatory)
- Navigation bar (optional)
- Content area (mandatory)

The image below provides an overview of the object page components.

*Image: Schematic visualization of the object page*

1. Dynamic page header
2. Navigation bar
3. Content area
4. Shell bar
5. Breadcrumbs
6. Global actions
7. Header content
8. Footer toolbar

The following sections explain these components in more detail.

### Dynamic Page Header (mandatory)

The dynamic page header contains key information about the object and provides the user with the necessary context. The header initially expands in display mode. It also contains global actions for the object, such as *Edit* or *Delete*.

*Image: Object page with collapsed dynamic page header*

Object page with expanded dynamic page header

The header consists of the following elements:

1. Breadcrumbs (optional)
2. Title (mandatory)
3. Subtitle (optional)
4. Header content (optional)
5. Object marker (optional)
6. [Header toolbar](../../ui-elements/header-toolbar.md) with global actions (optional)
7. Visual indicator for [header features](../page-layouts/dynamic-page-layout.md#header-features) (mandatory if the header can be collapsed and expanded)

*Image: Object page with collapsed dynamic page header*

If the object page is used in the [flexible column layout](../page-layouts/flexible-column-layout.md), it can also contain layout actions.

Please note:

- To display images and placeholders in the header, use the [avatar](../../ui-elements/avatar.md) control.
- The subtitle is now below the title. (In the former object page header, it was next to the title.)

For more information, see the [Dynamic Page Header](../page-layouts/dynamic-page-layout.md#header-title) section for the dynamic page layout.

**Warning:**

Always build the object page using the **dynamic page header** and not the former object page header. Using the old object page header creates issues that can’t be fixed retrospectively. Using the dynamic header will also ensure consistency across all floorplans and provide greater flexibility. For details, see the [Header](object-page.md#header-content-optional) section below.

**Hint:**

To use the dynamic page header in SAP Fiori elements, set the class “objectPageHeaderType” to “Dynamic”.

### Breadcrumbs

A breadcrumb is displayed above the object title. Limit the breadcrumb to the drilldown levels within the object page.

### Header Content (optional)

The header content displays app-specific contextual information. You build the content using containers, called facets.

The facets are arranged inline, with a left float. Each facet adapts its size to the content and makes optimal use of the space without truncating the texts. If the facets do not all fit on one line, those on the right wrap to the line below.

The header content is hidden by scrolling down the page or clicking the collapse indicator.

There are several types of header facets for different kinds of data. The facets must be implemented by the app team for standalone object pages. For SAP Fiori elements, they are predefined.

The following header facets are available:

- [Form (dataset)](object-page.md#form-facet-dataset)
- [Plain text](object-page.md#plain-text-facet)
- [Image](object-page.md#image-facet)
- [Key value](object-page.md#key-value-facet)
- [Micro chart](object-page.md#micro-chart-facet)
- [Progress indicator](object-page.md#progress-indicator-facet)
- [Rating indicator](object-page.md#rating-indicator-facet)

#### Form Facet (Dataset)

You can use the form facet to display datasets.

*Image: Header facets \-- Form facets*

Header facets \-- Form facet

A form facet consists of:

1. Title (optional)
2. Label-text pair (no more than 5 in a group)

- The labels can be invisible, but need to have a text for accessibility purposes.
- The labels can be icons, but need to have a text for accessibility purposes.
- Each text can hold a link.

**Hint:**

For **non-SAP Fiori element object pages** only:

For each label-value pair in the form header facet, use a *sap.m.Label* and a sap.m.Text or sap.m.Link, nested within an sap.m.HBox.

#### Plain Text Facet

You can use the plain text facet to display a continuous text in the header.

Header facets \- Plain text facet

*Image: Rating indicator facet \- Single rating*

A plain text facet consists of:

1. Title (optional)
2. Text

You can have links inline in the continuous text. They can navigate to another page or open a [quick view](../../ui-elements/quickview.md). The text can contain more than one link, with different actions.

The default width of the facet is 320 px. The width of the facet doesn’t adapt to its content, but when the headline is broader than the facet width, the header wraps. You can also set a specific width to make optimal use of the given space.

**Hint:**

For **non-SAP Fiori element object pages** only:

To set the width of the plain text facet, nest the text within an sap.m.HBox and set the property:width of the sap.m.HBox.

#### Image Facet

You can use the image facet to show a picture of the object or a user profile.

*Image: Header facets \-- Form facets*

Header facets – Image facet specification

The header can have either one image facet or no image facet. The position of the image facet is fixed to the left. The image can have a press event. The default press event enlarges the image. When the header collapses, the image facet moves to the left of the title and becomes smaller.

**Guideline:**

Always use the [avatar control](../../ui-elements/avatar.md) for the image in the header. This applies to both expanded and collapsed images.

#### Key Value Facet

You can use the key value facet to highlight important data or KPIs.

*Image: Header facets – Key value facets with KPIs and a status*

A key value facet contains:

1. Title (mandatory)
2. Text or number in a larger font size

If the key value facet is used with a text, such as a status, you can also display an icon to the right of the text. This icon must only be used as a visual cue for the text it relates to, and not to add more information.

**Hint:**

For **non-SAP Fiori element object pages** only:

Larger value texts are now possible following the introduction of new properties for the [object status](../../ui-elements/object-display-elements.md#object-status) and [object number](../../ui-elements/object-display-elements.md).

#### Micro Chart Facet

*Image: Header facets \-- Form facets*

Header facets – Micro chart facets

A micro chart facet consists of:

1. Title (mandatory)
2. Subtitle (optional)
3. Micro chart (mandatory)
4. Footer text (optional)

To display the unit used in the micro chart, use the footer.

The following micro charts can be used in the micro chart facet:

- [Bullet chart](../../ui-elements/bullet-micro-chart.md)
- [Column chart](../../ui-elements/column-micro-chart.md)
- [Line micro chart](../../ui-elements/line-micro-chart.md)
- [Comparison chart](../../ui-elements/comparison-micro-chart.md)
- [Delta chart](../../ui-elements/delta-micro-chart.md)
- [Harvey ball chart](../../ui-elements/harvey-ball-micro-chart.md)
- [Radial chart](../../ui-elements/radial-micro-chart.md)

The micro chart facet can have a click event on the chart itself. This can lead to a page with a bigger chart or open a quick view, for example.

For more information, see [Micro Charts](../../ui-elements/micro-chart.md).

#### Progress Indicator Facet

A progress indicator facet consists of:

1. Title (mandatory)
2. Subtitle (optional)
3. Progress indicator
4. Footer text (optional)

For more information, see [Progress Indicator](../../ui-elements/progress-indicator.md).

*Image: Rating indicator facet \- Single rating*

#### Rating Indicator Facet

You can use the [rating indicator](../../ui-elements/rating-indicator.md) facet to display a single rating value or an aggregated rating (such as an average rating for a product). The facet structure is slightly different in each case.

##### Single rating value:

The single rating consists of:

1. Title (mandatory)
2. Subtitle (optional): Displays supplementary texts
3. Rating indicator

*Image: Rating indicator facet \- Single rating*

##### Aggregated rating

The aggregated rating consists of:

1. Title (mandatory)
2. Subtitle (optional): Indicates the amount of data being aggregated.
3. Rating indicator
4. Footer text (mandatory): Displays the exact aggregation value. Use the format “\<average rating\> out of \<maximum rating\>”. For the average rating, use the exact value with one decimal place.

*Image: Rating indicator facet \- Aggregated rating*

**Guideline:**

We recommend the following property settings when using the rating indicator in header facets:

- Show 5 symbols as the default.
- Use the *Favorite* icon as the symbol.
- Display half-stars to represent decimal values.

### Navigation Bar

In the object page layout, you can have several sections and structure them in one of two ways:

- Anchor bar navigation (default)
- [Tab navigation](object-page.md#tab-navigation)

**Guideline:**

Use tab navigation if your object page covers different topics that each have complex content, such as long tables or lists. With it, the content area displays one section at a time.

#### Anchor Bar Navigation

The anchor bar is the default navigation control for the object page. It consists of a series of anchor links, arranged horizontally beneath the header. The anchors represent sections or subsections of the page. Clicking a link makes the screen scroll to the corresponding section of the page while the anchor bar remains visible.

*Image: Object page – Anchor bar navigation*

*Object page – anchor bar navigation*

1. Active anchor
2. Inactive anchor
3. Subsection dropdown
4. Subsection
5. Subsection dropdown indicator
6. Overflow carousel button
7. Overflow menu button
8. Overflow menu dropdown
9. Section (hover) in overflow menu
10. Section in overflow menu
11. Subsection in overflow menu

**Hint:**

Make sure that the UpperCaseAnchorBar property is disabled and that you enter the anchor bar labels in **title case** (for example: *Contact Information*).

##### Overflow

If there are more anchors than the screen can accommodate, the remaining anchors move into an overflow menu. The overflow button on the right of the navigation bar (:icon-overflow) opens a hierarchical dropdown list of all sections and subsections. When the user scrolls down the page, the anchor links scroll horizontally to ensure that the active anchor is always visible.

You might also see a small right arrow on the anchor bar. This arrow allows you to scroll horizontally to reveal any hidden content, and only appears when you hover over the overflow menu. In the meantime, this arrow has been replaced by the overflow menu button, but is still supported technically for legacy reasons.

##### Responsiveness

On small screens, the anchor bar becomes a dropdown list. The text field of the dropdown list shows the section currently selected. Clicking the dropdown menu opens a hierarchical list with all the sections and subsections of the page.

##### Behavior and Interaction

| **Click / Select:** | **Action:** |
|---|---|
| Anchor link | Scrolls the page to the title of the selected section. |
| Arrow next to section anchor with several subsections | Opens the submenu. |
| Item in the overflow list | Scrolls the page to the title of the respective section or subsection. |
| Keyboard left and right arrows | Move between anchor links. |
| Fade area to the left or right of the anchor bar | Causes an overflow arrow button to appear (compact mode only). The overflow arrow button is always visible in cozy mode. |
| Overflow scroll button (right arrow) | Scrolls the anchors horizontally to bring anchors that are hidden in the overflow into view. |
| Overflow menu button () | Displays a hierarchical dropdown list with all the sections and subsections of the page. |

#### Tab Navigation

Tab navigation is a variant of anchor bar navigation and handled by the object page floorplan. The tab bar works in a similar way to the icon tab bar, but is not the same control.

Like anchor bar navigation, tab navigation:

- Arranges a series of tab links horizontally beneath the header, and is always visible
- Represents page sections with the tabs, and displays subsection menus , when they exist

Unlike the anchor bar navigation, the tab navigation:

- Displays one section in the content area at a time, so scrolling to another section is not possible
- Displays no section title in the content area. The active tab displays the section title above the section content.

*Image: Object page \-- tab bar navigation*

*Object page – Tab navigation*

1. Tab navigation
2. First subsection
3. Second subsection

If you set the tab bar property (useIconTabBar = “true”), the navigation bar displays tabs instead of anchors. The object page only supports text-only tabs; icon tabs and icon/text tabs are not available. The object page sections and subsections are reflected in the tab navigation: sections of the object page become the tabs, and subsections become the internal content of the tab. The tabs can have an item counter, which is displayed in parentheses next to the title of the tab.

On small screens, the tab bar uses the same horizontal carousel [overflow](object-page.md#anchor-bar-navigation) pattern as the icon tab bar. This differs from the dropdown approach used for the anchor bar.

#### Subnavigation

To make it easier to reach specific content on a long tab page, tabs can have subnavigation. Subnavigation is optional, but the default state is set to “true” and a dropdown arrow is shown next to the tab. Clicking on the dropdown arrow displays a dropdown menu with the subsection anchors for that tab. Applications can decide which tabs are enabled for anchor subnavigation by setting their property to “true”.

### Content Area

The object page content consists of sections and subsections arranged in a column layout.

#### Sections

Sections contain **only subsections**. They provide the basic structure for navigation.

A section consists of:

- A title that is displayed in the navigation bar
- Subsections

Sections cannot contain controls.

#### Subsections

Subsections hold **content**.

A subsection includes:

- A title with an (optional) item counter
- A toolbar with actions (optional)
- Content
- Mixable related content (optional)
- Controls inside subsection (optional)

Subsection content is arranged according to the column layout approach for the respective screen size.

Subsections have a progressive disclosure mechanism to show and hide content. App developers can specify which content is shown initially, but the user can always choose to display everything by selecting the toggle button *Show More / Show Less* at the bottom right of the subsection.

#### Content Area Titles

For applications developed with SAP Fiori elements for OData V4, the object page automatically handles the titles according to the guidelines in the images and tables of this section.

For freestyle applications, developers may need to explicitly display or hide the titles, define their styling, and align actions to comply with the guidelines.

##### For Anchor Bar Navigation

**Guideline:**

To optimize space in the content area and avoid redundant titles, for each section, display:

- One title with section-level styling
- Additional titles only to label distinct contents in the section

See the following example.

*Image: Object page \-- tab bar navigation*

Titles in content area for anchor bar navigation

| Section content | In the content area, give a title to the: | The anchor bar displays titles for that: |
| --- | --- | --- |
| 1\. One subsection | Subsection only, the title is automatically displayed at the section level:  *General Information*  The subsection actions are aligned with the title. | Subsection, promoted to the section  No subsection menu  is displayed. |
| 2\. Two or more subsections | - Section: *Product Information* - Subsections:  *Features*  and *Detailed Specifications* | - Section - Subsection menu |
| 3\. Two or more subsections:   - The first contains one table control . - The second contains one or more facets, images, or forms . | - Section:  *Supplier* - Table:  *Alternative Suppliers (2)* - Second subsection:  *Supplier Details*   Give the same title to the first subsection and the table.  Hide the subsection title and apply subsection (H5) styling to the table title.  The table item counter is displayed in parentheses next to the title.  The table toolbar actions are aligned with the title. | - Section - Subsection menu   The first subsection title is displayed in the menu, although it’s hidden in the content area.  Give the same title to the first subsection and its table to help orient users. |
| 4\. One subsection that contains one table control | Table only:  *Bill of Materials (2)*  Give the same title to the subsection and the table.  Hide the subsection title and apply subsection (H4) styling to the table title.  The table item counter is displayed in parentheses next to the title. The table toolbar actions are aligned with the title. | - Subsection, promoted to the section   No subsection menu is displayed.  The subsection title is displayed in the menu, although it’s hidden in the content area.  Give the same title to the subsection and its table to help orient users. |

**Hint:**

Application developers need to ensure that the control title has the right styling and ARIA-level in the content area. The ARIA-level depends on the application.

**Title Styles with Anchor Bar Navigation**

When a section contains a single subsection with a single table **or** chart control, and:

- No other content, the control title should be H3 style
- Other content, the control title should be H4 style

When a subsection contains a form, the form title should be H5 style.

#### Responsiveness

The content blocks in a subsection display in a row. The width of the row depends on the column layout for the respective screen size. If there is not enough space to display a content block, it wraps to the line below.

*Image: Object page – Content responsiveness*

**Hint:**

For **non-SAP Fiori element object pages** only:

The content of the dynamic page header, navigation bar, (sub)section titles, and subsections must be vertically aligned. To achieve this, apply the sapUxAPObjectPageSubSectionAlignContent CSS class to the content of the subsections and set the width property to “auto”.

#### Forms within the Object Page

Form columns can be displayed with the standard number of columns or more to allow application teams to efficiently handle information density.

**Guideline:**

We recommend you optimize the information density of forms on:

- Extra large screens that allow the display of 6 columns, if short titles are used.
- Large and medium screen that allow the display of more columns between the breakpoints for the screens.

For guidance on layout columns and content density for form content in the object page, see [Responsiveness](object-page.md#responsiveness-2).

Forms are located within subsections. They follow the column design of the object page, whereby each form group is arranged into a column. The title of the form is given by the subsection header. To improve access to the different forms we recommend always using one subsection per form, rather than placing multiple forms into one subsection.

To add actions, use the subsection header. For actions at the group level, use a group header. To prevent confusion, we recommend inserting actions only in one place, depending on the use case.

Use top-aligned labels for form fields. Top-aligned labels are known to reduce completion times and are the best approach for forms requiring localization or long labels. Using top-aligned labels also prevents issues with the spacing between the label and form field, which can occur with left- and right-aligned labels.

You can enable users to show and hide forms, groups or label-value field pairs using the *Show More / Show Less* toggle button.

SAP Fiori elements provide an option to show or hide fields on small screen devices based on their importance.

**Hint:**

You can set the importance of a field using the UI.Importance annotation type ("High", "Medium", or "Low"), the fields are shown or hidden depending on the screen size. If you do not specify the UI.Importance annotation, the default is set to "High" and the field is shown on all device types.

#### Blocks

Layout blocks allow content to be aligned within the columns as follows:

- Layout 1: Occupies the maximum available horizontal space of one column.
- Layout 2: Occupies the horizontal space of only two columns. If there is only one column available, it occupies one column.
- Layout 3: Occupies the horizontal space of three columns. If there is only one column available, it occupies one column. If there are only two columns available, it occupies two columns.

To show and hide blocks, you can use a *Show More* / *Show Less* toggle button. Do not use the [panel](../../ui-elements/panel.md) container in the object page content area.

*Object page – Block base*

#### Tables

When a section or subsection contains one table and no other content, remove the redundant table title so the section or subsection title serves as the table title. In the subsection, also reduce the vertical space.

Grid tables in sections must have at least 4 rows, and the maximum number of rows visible will depend on the window size. To prevent any need for the user to scroll to access the horizontal scrollbar, keep the table within the screen size limitations. This may not be possible in all use cases, for example, if the table contains a large data volume, then you must use two scrollbars.

In an object page with anchor bars, use no more than 4 grid tables to prevent cognitive overload. (Consider using different sections between multiple tables to ease the burden, except for table comparison use cases.) To include more than 4 grid tables, place them in individual tabs.

To embed analytical tables or tree tables in an object page, use an object page with tabs and place each table in its own tab. If you are using a scrollable object page without tabs, use responsive or grid tables instead, and offer navigation to another page with the respective table type.

Depending on the number of table items, use one of the following loading behaviors:

| **Number of Table Items:** | Use: |
|---|---|
| Up to 20 | Items can be displayed right away |
| Up to 100 | Lazy loading |
| More than 50-100 but less than 200 | Tab navigation |
| More than 200 or tab approach is unsuitable | Navigation to another page |

If a table is expected to have more than 20 items, use one of the 3 options below for long tables.

For all three options, we recommend **providing a search**, and if feasible, **sorting and filtering for the table** in the object page. **Avoid grouping.**

*1\. Lazy Loading Behavior (“More” button)*

If you expect up to 100 items, use the [*More* button](../../ui-elements/responsive-table.md#layout) of the responsive table. The initial number of items shown depends on the height of the rows. We recommend initially showing 10 items, but not more than 20\. If there is more than one table in the object page, only use this option for tables with up to 50 expected items.

*2\. Tab Navigation*

If you expect to have more than 50 to 100 items, but fewer than 200, using the object page with tab navigation instead of anchor navigation also solves the problems associated with long tables. To enable the scroll-to-load behavior, the table must be the only or last element within a tab.

*3\. Navigation to Another Page*

For tables with more than 200 items, or when the tab approach is unsuitable, restrict the size of the table in the object page to a reasonable number of items. We recommend showing a preview of only 10 items, but not more than 20\. This can be achieved using predefined filters and/or by sorting the table. If necessary, you can also set a fixed number of items (such as the top 10). To enable the user to work with the entire table, offer navigation to a separate page, such as a list report, subobject page, or dynamic page with the respective table type. To do this, place a right-aligned link below the table with the label *Show All (x)*, where x represents the total number of items in the table.

*Image: Table with navigation to a separate list report*

#### Representation of Child Pages

In object pages with drilldown navigation, child pages are represented in two ways:

- Breadcrumbs: A breadcrumb is displayed above the object title. Limit the breadcrumb to the drilldown levels within the object page.
- Paging buttons: Up and down arrows in the [layout action area](../page-layouts/dynamic-page-layout.md#header-title) allow the user to navigate between subitems without going back to the original list.

### Footer Toolbar

Use the footer toolbar for closing and finalizing actions in edit, create, and display modes. It remains sticky and visible, regardless of scroll position.

#### In Edit and Create Modes

The footer toolbar supports a natural top-to-bottom flow: The user works through the page content and finalizes the work at the bottom of the page.

Always offer *Create* or *Save*, and *Discard Draft* or *Cancel* (for non-draft applications) to allow users to save or abandon their changes.

For additional finalizing actions that require the object page to be saved first, such as submitting or releasing a document, name the button for **both** the save and the finalizing actions, for example, *Save and Submit* or *Save and Release*.

Offer *Save* in the [secondary button styling](../../ui-elements/button.md) to allow users to save their work without finalizing it. In SAPUI5, you implement this styling with the **type=”ghost”**.

#### In Display Mode

Place finalizing actions:

- In the footer toolbar only when the user must review all the page content before acting, for example, *Approve* or *Reject* in an approval scenario
- In the header toolbar in all other cases

**Guideline:**

**Button Styling and Placement**

- For positive finalizing actions such as *Approve*, use the [positive button styling](../../ui-elements/button.md).
- For negative finalizing actions such as *Reject*, use the [negative button styling](../../ui-elements/button.md).
- Place positive and negative actions leftmost in the toolbar for visual priority, and don't add a [primary or emphasized button](../../ui-elements/button.md).
- Place a [primary or emphasized button](../../ui-elements/button.md) leftmost in the toolbar for the most important action on the page only when there are no positive or negative actions in it.
- For negative actions like *Discard Draft* or *Cancel* use the default style.
- All other actions use the [secondary action styling](../../ui-elements/button.md). In SAPUI5, implement **type=”ghost”** to achieve this style in the footer toolbar.

## Behavior and Interaction

The basic layout of the object page in terms of header, navigation, and content remains the same in all modes (display, edit, create).

### Initial Focus

When the object page is loaded, set the initial focus as follows:

- If the object page is in edit mode, set the focus on the first empty mandatory field.
- If there are no mandatory fields, set the focus on the first editable element or first action.

### Edit

The object page can contain a mixture of editable and read-only content.

Use the same content layout for both display and edit mode – content should not change location when the user switches between display and edit modes.

For global and local editing guidelines, see [Object Handling (Create, Edit, Delete)](../../foundations/best-practices/global-patterns/object-handling/manage-objects.md).

There are two ways of editing header content depending on whether you’re implementing Global Edit or Partial Edit, both of which are explained below.

#### Editing header content in Global Edit mode

Because the header snaps on scroll, there are no editable forms in the header itself, so if you’re dealing with editable header content, a temporary “Header” section is generated above all the other sections of the page where the header content can be edited. The same principle applies if your object page only has one section and there is editable content in the header, except a temporary navigation bar should be generated as well. Any changes made to the header are not reflected until the user saves them.

When there is editable content in the header, the title bar information and all editable fields from the header container move from the header to the temporary “Header” section and non-editable content displays as read-only. You can leave out header content that doesn’t make sense in edit mode (for example, aggregated values that are calculated from several sources, KPIs, or micro charts). If only a few fields in the header are editable, and they match an existing section, they are moved to that section. In this case, no editable header section appears. The header container in edit mode can also contain independent facets that are not included in the header content in display mode which provide information to assist editing.

**Guideline:**

The temporary “Header” section for editing header content requires manual implementation for freestyle applications. Consider whether it’s better to place editable content in the object page sections instead of in the header.

**Hint:**

The temporary “Header” section described comes out of the box with SAP Fiori elements. With freestyle applications, it needs to be implemented manually.

#### Editing header content in Partial Edit mode

The user can edit the header content separately by pressing the *Edit Header* button.

If there are only a few elements to edit, the partial edit triggers a dialog.

If there are too many elements to fit in a dialog, the partial edit triggers a subpage. The subpage contains all editable information from the header. However, it differs from the “Header” section in global edit mode in that it has no action buttons in the toolbar, no navigation, and no breadcrumbs.

#### Create and edit subobjects

The following options are available for creating or editing subobjects:

- Navigation to a subobject page
- Inline create or inline edit in a [table](../../ui-elements/responsive-table.md#add-items)
- Dialog containing the fields of the object

To enable users to create subobjects inline, offer an *Add* or *Create* button on the table toolbar. Clicking the button creates a row at the top of the table. Pressing **Ctrl\+Enter** has the same effect.

If the subobject has less than 8 fields, use a dialog or the inline create/edit option (no separate page for the subobject). Exceptions can apply if additional content for the subobject is available but not part of the edit process, or if other apps need to offer deep links to the subobject page.

#### Edit Actions in Display Mode (freestyle apps only)

The standard flow is to switch to edit mode for edit and delete actions. However, in some cases, it can be helpful to offer certain edit actions in display mode as well.

You can offer edit actions in display mode if:

- Switching to edit mode would inconvenience the user. This is especially true if the change is small and quick, and switching to edit mode would take longer than making the change.
- The change does not impact a critical flow or result in technical inconsistencies.

*Examples:* Adding a comment, uploading a file

Do not offer edit actions in display mode if:

- The change has a critical impact on business data/follow-on processes.
- The change requires a finalizing action.

*Example:* Deleting a sales order item would affect the entire sales order and dependent data.

When offering delete actions in display mode, always show a delete confirmation dialog. For more information, see:

- [Delete Objects – Object Page](../../foundations/best-practices/global-patterns/object-handling/delete-objects.md#delete-from-object-page)
- [Delete Objects – Top Tips](../../foundations/best-practices/global-patterns/object-handling/delete-objects.md#top-tips)

#### Unsaved Changes

If [draft handling](../../foundations/best-practices/global-patterns/object-handling/draft-handling.md) has been implemented, documents are automatically saved as draft versions in the background. An editing icon to the right of the object title indicates that a draft version exists. In other words, either the current user or another user has made changes, but not yet actively saved the document (“unsaved changes”). Do not show the editing icon for unsaved changes if draft handling is not supported.

Selecting the editing icon invokes a popover with more information about the unsaved changes. This normally states:

- Who made the changes
- When the last changes were made

The popover closes when the user clicks outside the popover or clicks the :icon-decline(*Close)* icon.

*Image: Unsaved changes popover*

### Create

Create mode is similar to edit mode, except that the user creates a new object and defines a title for it. Until the new object title is known, display the placeholder text “New ” (for example, *New Purchase Order*). Replace the placeholder text with the actual name or ID of the new object as soon as this has been entered or generated.

Consider using the [wizard floorplan](../../ui-elements/wizard.md) instead of the object page floorpan if:

- You need to guide the user through a series of steps when a new object is created.
- You need a progressive disclosure approach for the creation process.
- The creation process is not linear, but can have different paths, depending on the information selected.
- The user is not familiar with the creation task.

### Loading Behavior

The object page loads in a “growing” mode. This means that the object page loads section by section to show users some content before the whole page is loaded. Scrolling down the page triggers loading for the sections below. Hidden items in sections are only loaded (and rendered) by clicking the *Show More* button for the section.

If loading takes a long time, a busy indicator is shown on top of the section or item until the content is loaded and visible.

SAP Fiori elements uses a skeleton template with generic placeholders. For more information, see [Placeholder Loading](../../ui-elements/placeholder-loading.md).

*Image: Busy indicators for sections still loading*

## Message Handling

### In Display Mode

The following controls can provide messages to users in the object page in display mode:

1. Generic tag
2. Message strip
3. Object status

#### Generic Tag

The [generic tag](../../ui-elements/generic-tag.md) displays KPIs and situations.

*Image: Object page with different messaging options*

#### Message Strip

You can place a [message strip](../../ui-elements/message-strip.md) in the header or in a section in the content area:

- **Header**\
  Show the message strip in the header if the information relates to the whole object.

Place the message strip between the object page title and the header content. When the header is collapsed, it remains visible.

- **Content area section**\
  Show the message strip in the content area section if the information relates to a specific section.

Place the message strip at the top of the section above the section title.

Use a single message strip with a single message per area. Do not stack several message strips together.

A message strip can display:

- A call to action, such as a task that the user must perform
- Temporary information that the user needs to know
- An issue that is not related to a form field
- The object status if the object status control is too small to convey the information.
- For a brief status text, use the [object status](../../ui-elements/object-display-elements.md#object-status) control.

If you decide to display both the message strip and the object status control, they should not repeat the same information.

- Brief guidance on how to use or read the page.

If the object page requires multiple hints for the user, consider using SAP Companion instead.

#### Object Status

The [object status](../../ui-elements/object-display-elements.md#object-status) displays a brief description of the object status.

*Image: Object page with message strip and collapsed header*

*Image: Object page with message strip in a section*

### In Edit Mode

In edit mode, use the [message popover](../../ui-elements/message-popover.md) to help validate forms and tables as a single object.

## Responsiveness

The object page floorplan is responsive and supports all SAP Fiori screen sizes: small (S), medium (M), large (L), and extra large (XL).

For standard columns provided by the form, see the [Form / Simple Form](../../ui-elements/form.md#responsiveness).

### SAP Fiori Elements: Extended Columns Feature

SAP Fiori elements, by default, provide reduced content density for form content:

- Small: 1 column
- Medium: 3 columns
- Large: 4 columns
- Extra large: 6 columns

### Use

- For general content or for forms that contain longer text/label value pairs, use the **standard column distribution** provided in [Form / Simple Form.](../../ui-elements/form.md#responsiveness)
- For forms that contain short text/label value pairs in SAP Fiori elements, use the **extended column feature** to improve information density.

### Extra Large Screens

#### Responsiveness of Form Content

For size XL, we recommend using the full 6 columns for forms with a lot of content. This gives you greater flexibility when you organize the form content and the groups

**Guideline:**

- **Use the default balanced option** to spread the content of the form group or groups evenly across a maximum of 4 columns.
- **Use the extended column option** to spread the content of your form and group or groups evenly across 6 columns.

*XL screen extended (up to 6 columns)*

### Large Screens

#### Content Density of Forms with Large Screens

Forms on an L screen have 3 columns by default. You can increase the number to as many as 4\.

**Guideline:**

- **Use the default balanced option** to spread the content of your form group or groups evenly across a maximum of 3 columns.
- **Use the extended option** to spread the content of your forms and group or groups evenly across 4 columns.

*Large Screen Extended (4 columns)*

### Medium Screens

#### Content Density of Forms with Medium Screens

Forms on an M screen have 2 columns by default. You can increase the number to 3\.

**Guideline:**

- **Use the default balanced option:** to spread the content of your form group or groups equally across 2 columns.
- **Use the extended option:** to spread the content of your forms and group or groups equally across 3 columns.

*Medium screen extended (3 columns)*

### Small Screens

Forms on an S screen (smartphone or small desktop screens) have one column by default.

*Small screen with form content (1 column default)*

## Guidelines

### Dynamic Page Header

Use the header to set the context. Ensure that it is clearly structured and contains only essential information. Too much information impedes the main purpose of providing clear context.

**Hint:**

**How to achieve a small header:**

- The header container is always optional. If there is no important data to be displayed, you can omit it. In this case, only the header title bar is shown.
- Omit the image if it is not necessary. It is generally the tallest element in a header container.
- Use a light theme to reduce the emphasis on the header if it doesn’t contain much information.
- Consider moving information from the header into a general information section.

### Actions

Arrange the actions in the header toolbar with care, and consider what matters most to the user:

- Highlight actions that are common or most important.
- Differentiate between secondary and generic actions.
- Use either a text button or an icon for an action, but not both.
- Use icons only for generic actions (such as :icon-action for *Share*). For all business actions, use text buttons.
- Place the most important actions on the left (actions go into the overflow from right to left).
- Establish a coherent visual approach.

For more information, see [Action Placement](../../foundations/best-practices/global-patterns/action-placement.md).

### Image Facet

If you intend to use images in the object header, consider the following:

- How will the user manage the images?
- How will the system block people without permission from editing images?
- How will these images be reflected in other floorplans if they are part of the object?
- If there are a large number of items, how would a user be able to manage images without having to navigate from page to page?
- Will the organization be able to manage the images?

### Tab Navigation

If you have a complex object page, use the tab navigation approach. This can be useful when a complex object page has performance issues in a flat view, or in response to a specific user preference.

### Content Area

- Avoid using the object page as a universal container for masses of information. Use the object page in accordance with the SAP Fiori principles: role-based, coherent, simple, and adaptive.
- Give your users quick and easy access to the information they need to complete their task(s). Use a progressive disclosure strategy to keep your interface clean. You can always provide additional information on request.
- Only present your users with information that makes sense for their industry, role, activity, and task.

### Dynamic Side Content

You can offer [dynamic side content](../../ui-elements/dynamic-side-content.md) alongside the object page under the following conditions:

- Use the side panel only for contextual content. Do not place finalizing or global actions in the side panel. This is because opening the side panel occupies the whole right side of the screen. There is no way to show it only below the header and anchor bar.
- Do not place object information in the side panel. This information should always be in the content area of the object page.

### Standard Naming Conventions

For all objects, follow the standard conventions for action buttons, the object name, and the title in the shell bar. For more information, see:

- [Object Handling – Naming Guidelines](../../foundations/best-practices/global-patterns/object-handling/manage-objects.md#naming-guidelines)
- [Launchpad Shell Bar – Page Title and Navigation Menu](../../ui-elements/shell-bar.md).

## Resources

#### Elements and Controls

- [Dynamic Page – Header](../page-layouts/dynamic-page-layout.md#header-title) (guidelines)
- [Action Placement](../../foundations/best-practices/global-patterns/action-placement.md) (guidelines)
- [Form / Simple Form](../../ui-elements/form.md) (guidelines)
- [SAP Fiori Elements – Object Page Header](../../discover/frameworks/sap-fiori-elements/object-page/object-page-header-sap-fiori-elements.md) (guidelines)
- [SAP Fiori Elements – Object Page Content Area](../../discover/frameworks/sap-fiori-elements/object-page/object-page-content-area-sap-fiori-elements.md) (guidelines)
- [SAP Fiori Elements – Object Page Footer Bar](../../discover/frameworks/sap-fiori-elements/object-page/object-page-footer-bar-sap-fiori-elements.md) (guidelines)
