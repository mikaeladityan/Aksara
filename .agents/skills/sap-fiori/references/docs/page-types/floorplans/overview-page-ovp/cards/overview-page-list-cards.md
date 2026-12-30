# Overview Page – List Card

List cards display items or links in various formats, including list, bar chart, and link types, with options for icons and images.

## Intro

**Lists with Different Flavors**

List cards display a set of items or links in a list format. The [overview page](../../../../ui-elements/list-overview.md) supports three types of list card: list card, bar chart list card, and link list card. You can also show icons and images. For general information on cards, see [Cards](../overview-page-card.md).

## List Card

#### Overview Page \- List Cards

List cards are a type of [object group card](../resizable-card-layout-overview-page.md), and display a set of items in a vertical list. List cards use the [sap.m.List](../overview-page-card.md) container in the content area.

### Navigation

Clicking the **header** area of a list card opens the parent application, which uses the same filter as the annotated card, and shows a list of all the objects returned for the result set. The counter indicates how many items are showing on the card in relation to the total number of relevant items: *\[Items on Card\] of \[Total Items\]*, as in *5 of 40*.

Clicking a **list item** (row) on the card opens the detail view for that specific item in the same parent application. Only aggregate list items in exceptional cases.

Because the header area and line items are based on the same result set, they must always link to the same target application. You can also integrate a [view switch](../overview-page-card.md#view-switch) inside the content area of a card.

### List Item Types

Two different list item types are available:

- The **standard list item** always shows 3 pieces of information and inherits the properties of the SAPUI5 control [sap.m.StandardListItem](../../../../ui-elements/standard-list-item.md).\
  You can also show an (optional) icon or image on the left.
- The **extended list item** can show up to 6 pieces of information and inherits the properties of the SAPUI5 control [sap.m.ObjectListItem](../../../../ui-elements/object-list-item.md).

In addition, you can display the data on the right-hand side in [semantic colors](../../../../ui-elements/carousel.md).

You can only use one type of list item on any given card.

*Image: Standard list item*

*Image: Extended list item*

### Size of a List Card

The [fixed card layout](../overview-page-fixed-card-layout.md) defines a specific size. The height of list cards can vary, depending on the number of text fields. Show no more than five standard list items and no more than three extended list items on one card. To see the full result set, the user needs to navigate to the parent app.

In the [resizable card layout](../resizable-card-layout-overview-page.md), users can see more content/insights by resizing the cards.

## Bar Chart List Card

#### Overview Page \- Bar Chart List Cards

Bar chart list cards are a type of object group card, and display a set of items in a vertical list. Unlike list cards, bar chart list cards are embedded in another component: the comparison micro chart. This allows you to display negative values and use [semantic colors](../../../../ui-elements/comparison-micro-chart.md).

### Navigation

Clicking the **header** area of a list card opens the parent application, which uses the same filter as the annotated card, and shows a list of all the objects returned for the result set. The counter indicates how many items are showing on the card in relation to the total number of relevant items: *\[Items on Card\] of \[Total Items\]*, as in *5 of 35*.

Clicking a **list item** (row) on the card opens the detail view for that specific item in the same parent application. Only aggregate list items in exceptional cases.

Because the header area and line items are based on the same result set, they must always link to the same target application. You can also integrate a view switch inside the content area of a card.

### Bar Chart List Item Types

Three different list item types are available:

- The **standard list item** always shows 3 pieces of information.
- The **condensed list item** can show up to 4 pieces of information.
- The **extended list item** can show up to 6 pieces of information.

You can only use one type of list item on any given card.

*Image: Standard list item*

*Image: Condensed list item*

*Image: Extended list item*

### Size of a Bar Chart List Card

The [fixed card layout](../overview-page-fixed-card-layout.md) defines a specific size. The height can vary, depending on the number of text fields. Show no more than five standard/condensed list items and no more than three extended list items on one card. To see the full result set, the user needs to navigate to the parent app.

In the [resizable card layout](../../../../foundations/visual/colors/colors.md), users can see more content/insights by resizing the cards.

## Link List Card

Link list cards allow you to display a collection of links or images that can reference both internal and external targets. Links and images are handled as two separate variants: list and image.

### Variant Type: List

#### Overview Page \- Link List Cards (List Variant)

The list variant shows a collection of links that can navigate to a target or open a popover with additional information. You can also show an optional subtitle below the link with a description or additional information. The link text and subtitle are each limited to one line.

You can display an icon or image before each link. For example, you might want to include app icons for set of links to recently-used apps, or images for a list of recent contacts. Use icons and images consistently:

- If you opt to use icons, show an icon before every link.
- If you include images, use a placeholder for images that are not available.

### Variant Type: Image

*Image: Overview page \- Link list card (image variant)*

The image variant uses the [sap.m.Carousel](../../../../ui-elements/link.md) control to display one or more images. If the carousel contains only one image, the *Previous* and *Next* icons and the paging indicator are not visible. The link and an optional subtitle are displayed above the carousel. The link text and subtitle are each limited to one line.

### Size of a Link List Card

In the [fixed card layout](../overview-page-fixed-card-layout.md), link list cards with the variant type “list” can have a maximum of 6 links. There is no maximum limit for cards with the variant type “image”.

In the [resizable card layout](../../overview-page.md), there is no maximum limit. Users can see more links by resizing the cards.

## Resources

Want to dive deeper? Follow the links below to find out more about the SAP Fiori overview page.

Implementation

[Overview Page – Cards](../overview-page-card.md)
