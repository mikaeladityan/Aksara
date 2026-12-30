# Cards Overview

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/cards-and-layouts/cards-overview) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/cards-and-layouts/cards-overview/usage)

Component: FioriMobileCard

## Intro

A card provides brief, related pieces of information and serves as an entry point, teaser, or preview of more detailed content.

*Intro 1 (image omitted)* <!-- offline: ../../../media/cards-overview-01-bfadfb14.png -->

*SAP Fiori for Android cards*

## Usage

**Do**

Use cards to:

- Display content from various sources by using nested components such as lists, calendars, KPIs, and more.
- Provide an entry point, teaser, or preview to more detailed content of a conceptual unit.
- Display information in a compact and easily scannable format.

**Don't**

Don’t use cards to display unrelated elements on them.

**Top tips**

- Make sure that a card focuses on a single topic and maintains internal coherence.
- Keep the height of a card, which is determined by its content, under the maximum limit of 520dp.
- Ensure that there is a clear indication on the card when a user selects it and a web browser is opened, for example, by incorporating an icon that indicates an external page is opened.
- When designing your layout, don’t use the inset grouped style (table view with rounded corners) as a substitute for the card component: the inset grouped style does not automatically transform a component into a card.

*Usage 2 (image omitted)* <!-- offline: ../../../media/cards-overview-02-98e14226.png -->

*Cards should focus on one topic*

*Usage 3 (image omitted)* <!-- offline: ../../../media/cards-overview-03-b2ca93af.png -->

*Don’t place elements within a card that do not relate to the same topic*

*Usage 4 (image omitted)* <!-- offline: ../../../media/cards-overview-04-7f450ef7.png -->

*Cards should display information in a compact format*

*Usage 5 (image omitted)* <!-- offline: ../../../media/cards-overview-05-35589d35.png -->

*Don’t include too many UI elements within a card*

## Anatomy

### Card Blocks

The content of a card is organized in so-called blocks.

**A. Card Container**

The card container is the element that holds the header, body, and footer of the card.

**B. Media**

A media block serves as a decorative element, for example, for content-related images.

**C. Header**

The card header, the card’s uppermost part, contains essential information about the card and its associated detail page content. It provides a quick overview of fundamental details such as the title, subtitle, and status of the card.

**D. Body**

The card body is the central part of a card that is used to provide additional information alongside the content shown in the card header. This allows for the presentation of in-depth details, data, or graphics relevant to the card’s context.

**E. Footer**

The card footer, located at the bottom of the card, is used for important or routine actions that directly impact the card’s functionality, such as “Approve’ or “Submit” actions.

*Card Blocks 6 (image omitted)* <!-- offline: ../../../media/cards-overview-06-5d34d538.png -->

*Anatomy of a card*

## Behavior and Interaction

### Interaction States

##### Selecting a Card

When a user presses a card, the ripple effect provides immediate feedback to indicate their selection.

*Selecting a Card 7 (image omitted)* <!-- offline: ../../../media/cards-overview-07-fbb23186.png -->

*When the whole card is selected, the ripple appears as an indicator*

##### Selecting an Interactive Element

When a specific element within the card, such as a card cell, is designed to be interactive, it is visually indicated by a ripple effect.

*Selecting an Interactive Element 8 (image omitted)* <!-- offline: ../../../media/cards-overview-08-53408076.png -->

*Interactive item selected within a card*

*Selecting an Interactive Element 9 (image omitted)* <!-- offline: ../../../media/cards-overview-09-b7937ecd.png -->

*Interactive element selected within a card*

### Navigation

When a card is selected, it triggers navigation to a designated page that provides more details, such as a list report page or an object details page.

*Navigation 10 (image omitted)* <!-- offline: ../../../media/cards-overview-10-792b0d5e.png -->

*Selecting a card redirects the user to a list report with more details*

When users engage with an interactive element within the card, such as an object cell, it triggers navigation to a dedicated details page that corresponds to the specific subject of that element.

*Navigation 11 (image omitted)* <!-- offline: ../../../media/cards-overview-11-4c28fcda.png -->

*Selecting an element within a card redirects the user redirected to an object details page with more details*

### Empty States

When there is no relevant content or data to display, it is important to include an empty state indicator within a card. This indicator serves as an informative message for users, letting them know that there is no information or data available at the moment or that new data needs to be created or uploaded.

*Empty States 12 (image omitted)* <!-- offline: ../../../media/cards-overview-12-227eeb4b.png -->

*Empty state if the entire card content fails to load*

If a component within the card fails to load, an empty state indicator is displayed in the body container.

*Empty States 13 (image omitted)* <!-- offline: ../../../media/cards-overview-13-38ac5a34.png -->

*Empty state if only the card body fails to load*

### Skeleton Loading

Skeleton loading is a design technique where a simplified and placeholder version of content is displayed to users while the actual data is being fetched or loaded. It provides users with a visual cue that content is on its way and improves the perceived performance of the interface.
There are three sizes based on the card blocks. This approach allows you to select a card size that reflects the loaded card size.

*Skeleton Loading 14 (image omitted)* <!-- offline: ../../../media/cards-overview-14-7e7f8b4f.png -->

*Skeleton loading on a small, medium, and large card*

## Variations

### Card Style

Card styles are designed to provide consistent legibility and functionality, allowing selection based on which best aligns with the screen design of the app.

**Information**

For accessibility reasons, avoid using a tonal button on a filled card; use a contained or text button instead.

**A. Elevated Card**

Elevated cards incorporate a drop shadow, which creates more distinction from the background than filled cards do, but less separation than outlined cards.

**B. Outline Card**

Outlined cards include a visible border surrounding the container, which can offer more emphasis compared to the other styles.

**C. Filled Card**

Filled cards offer a gentle separation from the background, emphasizing less than elevated or outlined cards.

*Card Style 15 (image omitted)* <!-- offline: ../../../media/cards-overview-15-aa1f7a55.png -->

*Card styles: elevated (left), outline (middle) and filled (right)*

### Card Orientation

There are two card orientations that offer greater flexibility in aligning content blocks. These orientations make it easier to determine which format best suits the card content and the screen layout.

#### Vertical

In vertical orientation, the content blocks stack atop one another, resulting in a card with increased height. This orientation is recommended in a carousel layout.

**Vertical Card Orientation Examples**

*Slide 1 of 2 (image omitted)* <!-- offline: ../../../media/cards-overview-16-075b71dd.png -->

*Slide 2 of 2 (image omitted)* <!-- offline: ../../../media/cards-overview-17-d2a4c778.png -->

#### Horizontal

In horizontal orientation, the media block is placed either to the left or right of the vertically stacked content blocks, creating a card with a wider dimension. This orientation is recommended in a list layout.

**Horizontal Card Orientation Examples**

*Slide 1 of 3 (image omitted)* <!-- offline: ../../../media/cards-overview-18-4b06902c.png -->

*Slide 2 of 3 (image omitted)* <!-- offline: ../../../media/cards-overview-19-14f010a2.png -->

*Slide 3 of 3 (image omitted)* <!-- offline: ../../../media/cards-overview-20-61044240.png -->

## Adaptive Design

The card system ensures that cards adjust seamlessly to different screen sizes and orientations.

For compact window size classes, cards are designed to be narrower to accommodate the limited screen width of phones, making efficient use of the available space in a portrait orientation.

For medium and expanded window size classes, cards can have a wider layout to take advantage of the increased screen real estate, resulting in a more spacious and visually appealing presentation of content.

### Cards in Panes

Panes can have different surface colors. Designing cards for each breakpoint ensures the card style works across all layouts. Keeping the same card style throughout ensures consistency. The support pane retains the container color at all breakpoints. In contrast, within the split pane, the detail pane can have a lighter container color, but adopts the surface color in compact mode.

*Slide 1 of 2 (image omitted)* <!-- offline: ../../../media/cards-overview-21-d3bd41f9.png -->

*Slide 2 of 2 (image omitted)* <!-- offline: ../../../media/cards-overview-22-dd16e302.png -->

Cards displayed in panes: expanded (left) and compact (right)

## Best Practices

The card component can be adjusted to different use cases by leveraging the flexibility of the card media, header, body, and footer.

*Slide 1 of 3 (image omitted)* <!-- offline: ../../../media/cards-overview-23-a8b3a36e.png -->

*Slide 2 of 3 (image omitted)* <!-- offline: ../../../media/cards-overview-24-b1d1a6ae.png -->

*Slide 3 of 3 (image omitted)* <!-- offline: ../../../media/cards-overview-25-7ed6790f.png -->

#### Block Width Configuration

To create a balanced layout in a horizontal card, it's recommended to set block widths using assigned weights. This method distributes space among the card blocks, determining how much space each block should have in relation to the others.

While weights generally guide space distribution, the media block can also be configured with an aspect ratio if specified in the media's image settings. When an aspect ratio is set, it takes priority over weights to ensure images display correctly without being stretched, squished, or distorted. The rest of the card's width is then allocated based on the weights assigned to each of the other sections.

*Block Width Configuration 26 (image omitted)* <!-- offline: ../../../media/cards-overview-26-09e6621a.png -->

*Configuration of blocks illustrated with schematics*

## Resources

Development: [Card System](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/mobile-cards.html)

SAP Fiori for iOS: [Cards Overview](https://www.sap.com/design-system/fiori-design-ios/components/cards-and-layouts/cards-overview)

SAP Fiori for Web: [Cards (SAPUI5)](https://www.sap.com/design-system/fiori-design-web/ui-elements/cards), [Cards (Web Component)](https://www.sap.com/design-system/fiori-design-web/ui-elements/card-web-component)

Related Components/Patterns: [Card Header](card-header.md), [Card Body](card-body.md), [Card Footer](card-footer.md), [Carousel Layout](carousel-layout.md), [Staggered Layout](staggered-layout.md)
