# Search

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/search) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/search/usage)

Component: FioriSearchView

**Information**

**Material Design 3 Standard Component**
Refer to the [Material 3 Search](https://m3.material.io/components/search/overview) guideline article provided by the Android operating system. Our design guideline serves as an extension, offering further details about specific topics.

## Intro

The search component enables users to efficiently find information by inputting a query into the search bar or text field in the search view, which then presents relevant results. Search is used to find and access content globally within an app or locally within any given screen.

*Intro 1 (image omitted)* <!-- offline: ../../../media/search-01-b80a785c.png -->

*Search bar in compact (left) and expanded window size class (right)*

## Usage

Use a search bar when search is a primary screen action.

**Top tips**

- Provide immediate search results when users start typing.
- Only show relevant icons or buttons inside the search bar.

## Anatomy

For more details about the anatomy of the [search bar](https://m3.material.io/components/search/specs#292f9f1b-9c83-4a55-b45d-e6f16a69bd88) and [search view](https://m3.material.io/components/search/specs#2c8a94af-5eaf-4da7-894c-5030a1a32115), refer to the M3 guidelines.

## Behavior and Interaction

### Focusing Search Bar

When focused, the search bar expands into a search view that shows previous search suggestions.

If search is an essential feature of the application, the search view can be integrated into navigation components such as the navigation bar, navigation rail, and navigation drawer.

*Focusing Search Bar 2 (image omitted)* <!-- offline: ../../../media/search-02-f973ee55.png -->

*Focus of search bar expands into search view*

*Focusing Search Bar 3 (image omitted)* <!-- offline: ../../../media/search-03-1a7703fa.png -->

*Focus of search bar opens a modal attached to the relevant pane*

### Tapping “Search” Icon Button

When the “Search” icon in the app bar is tapped, the search view is displayed.

*Tapping “Search” Icon Button 4 (image omitted)* <!-- offline: ../../../media/search-04-17cf2567.png -->

*Tapping “Search” icon button expands into search view in a full-screen modal.*

### Searching

Users can search by typing a query or choosing from an available suggestion. Suggestions may include previous searches and/or a list of possible search results based on the typed input.

Tapping “Enter” initiates a search and displays the results below the search bar.

While the results are displayed, the search text field remains visible but unfocused.

### Navigating Back

To remove focus from the search, users can tap the “Back” icon or use the [predictive back](https://m3.material.io/foundations/interaction/gestures#22462fb2-fbe8-4e0c-b3e7-9278bd18ea0d) by swiping left or right on of the screen to close the search view and keyboard.

### Scrolling

The search bar can either move with the content as users scroll and return when scrolling back, or it can stay fixed at the top of the screen.

## Variations

**Search Bar**

The search bar is a persistent and prominent search field located at the top of the screen. It is used when the search functionality is the main emphasis of the application.

*Variations 5 (image omitted)* <!-- offline: ../../../media/search-05-0e9eb69a.png -->

*Search bar on top of a list*

**Search Icon Button**

A “Search” icon is best used when search is not the primary focus of the app.

*Variations 6 (image omitted)* <!-- offline: ../../../media/search-06-8820aad8.png -->

*“Search” icon button as trailing element of the app bar*

**Search View**

The search view appears when users either tab the search bar or the “Search” icon button.

Depending on the use case, various behaviors and variants for presenting the search view are available.

*Variations 7 (image omitted)* <!-- offline: ../../../media/search-07-d915dbd9.png -->

*Search view in full-screen modal on compact window size (left) and as a modal sheet docked in the list pane (right)*

## Adaptive Design

### Search Bar

The search bar should remain within its designated area, scaling its width according to different layouts. As the parent container scales, internal elements should stay anchored to the left and right.

*Animation · Search Bar 8 (image omitted)* <!-- offline: ../../../media/search-08-c616d293.gif -->

Scaling behavior of a search bar from compact to expanded window size

### Search View

Depending on the use case and window size class, the search view behaves differently.

In compact window sizes, the search view is a full-screen modal.

In medium and expanded windows, it is displayed as a modal sheet docked to the search bar.

For a global search or a heavy search with a lot of suggestions or different content structures, it is recommended to display a full-screen model for all window size classes.

*Animation · Search View 9 (image omitted)* <!-- offline: ../../../media/search-09-da187e6d.gif -->

Scaling behavior of a search view from compact to expanded window size

## Resources

Development: [FioriSearchView](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/fiori-search-ui.html)

SAP Fiori for iOS: [Search Bar](https://www.sap.com/design-system/fiori-design-ios/components/navigation-and-search/search-bar)

Material Design: [Search](https://material.io/design/navigation/search.html)

Related Components/Patterns: [List Picker](../input-and-selection/list-picker-form-cell.md)
