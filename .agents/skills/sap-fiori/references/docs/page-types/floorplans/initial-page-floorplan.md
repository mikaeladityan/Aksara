# Initial Page Floorplan

The flexible column layout displays multiple responsive floorplans on a single page, adaptable to various screen sizes.

## Intro

The initial page floorplan allows the user to **navigate to a single object** to view or edit it. The interaction point on the screen is a single input field that relies on assisted input to direct the user to the object in as few steps as possible (using features such as value help and live search). If you need to display more than one object, use the [list report floorplan](list-report-floorplan-sap-fiori-element.md) instead.

*Image: Initial page interaction sequence*

## When to Use

### Use the initial page floorplan if:

- The user only needs to work on one object at a time. In this case, the list report floorplan would include a redundant step for viewing a list of items found by the search.

A typical use case for the initial page floorplan is a scanning app, where each new scan leads to an object with input fields. Once the user has submitted the entries, the screen is shown in read-only mode. The cursor returns to the input field, ready for the user to scan the next object.

### Do not use the initial page floorplan if:

- The search is supposed to return a list of objects. This is the scenario for the [list report floorplan](list-report-floorplan-sap-fiori-element.md).

It is also advisable to use only one input field for finding the object. If you need to include detail views, or allow the user to switch between views, offer these features when displaying the object itself.

## Components

The initial page is a floorplan based on the [object page](object-page.md), with a [dynamic page header](../page-layouts/dynamic-page-layout.md#dynamic-page-header) and a content area.

1. Shell bar (mandatory)
2. Dynamic page header (mandatory)
3. Content Area (mandatory)
4. Input field (mandatory)
5. [Header features](../page-layouts/dynamic-page-layout.md#header-features) (optional)
6. Footer toolbar (optional)

*Image: Initial page structure*

**Dynamic page header**

The header area can contain the same content as the object page and thereby follows its defined structure, except for the title, which is replaced by an input field. The header initially displays in collapsed mode but expands when the user performs a search or finds an object using the input field. Choose the [selection control](../../foundations/best-practices/ui-elements/which-selection-control-to-use.md) best suited to your use case.

**Content area**

The content area is used to display the object. It can contain a navigation bar, sections, subsections, forms, and tables.

## Behavior and Interaction

### Initial Focus

When the initial page is loaded, set the initial focus on the input field in the header title area.

### Live Search

The input field serves as the single starting point for finding the object. The assisted input uses the [live search feature](../../ui-elements/search.md) (search-as-you-type) to speed up the search. The live search feature can show anything from one attribute to an entire table of values. To guide the user, you can use an [illustrated message](../../ui-elements/illustrated-message.md) to display a hint, such as *Enter the ID manually* or *Scan the code*.

*Image: Initial page with live search*

### Initial Screen with dialog

If multiple hits are possible for the same search terms, you may need to implement a [select dialog](../../ui-elements/select-dialog.md), [table select dialog](../../ui-elements/table-select-dialog.md), or [value help dialog](../../ui-elements/value-help-dialog.md). These dialogs let the user narrow down the list of items based on more specific criteria. When the user selects an object from the list, the dialog closes and the object is displayed in the content area.

*Image: Initial page with dialog*

### Behavior of the Search Field

The content of the dynamic page header is initially collapsed and cannot be expanded. The input field is located in the header title area of the object page. If no other additional actions are provided, set the focus to the input field . This allows the user to enter the search term directly without clicking into the field. However, only consider doing this if there are no other elements that could be blocked by it, such as the on-screen keyboard on touch devices.

Once the user finds an object, the dynamic page header expands and displays the relevant information for the object.

The dynamic page header collapses on scrolling or by user interaction, but the input field for performing a different search is always visible.

If the user enters new search terms in the input field, the focus moves away from the field and the app triggers a new search. If no results are found, the initial view of the page is shown – with a collapsed header and a corresponding message in the content area.

*Image: Initial page with error message*

## Responsiveness

The initial page features a single interaction point for the user: the input field near the top of the screen. Place the input field inside header title bar (sap.f.DynamicPageTitle). Configure the width to fit the width of the longest text (allowing some additional space for other languages), but do not make it significantly wider. When you set the maximum width of the input field, also consider the width available on mobile devices.

The field should never be as wide as the screen (except on smartphones).

*Image: Initial page floorplan \- Size S*

*Image: Initial page floorplan \- Size L*

## Related Links

#### Components

- [Input Field (with value help)](../../ui-elements/input-field.md)

**Layouts and Floorplans**

- [Dynamic Page Layout](../page-layouts/dynamic-page-layout.md)
- [Floorplan Overview](../floorplan-overview.md)
- [Object Page Floorplan](object-page.md)
