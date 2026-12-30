# Search Pattern

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/search-pattern) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/search-pattern/usage)

Component: FioriSearchView

**Information**

**Material Design 3 Standard Component**
Refer to the [Material 3 Search](https://m3.material.io/components/search/overview) guideline article provided by the Android operating system. Our design guideline serves as an extension, offering further details about specific topics.

## Intro

A search involves the following: activating the search field, typing a search query, and displaying the search results.

*Persistent search on map (image omitted)* <!-- offline: ../../../media/search-pattern-01-bec0b413.png -->

*Persistent search on map*

## Usage

The search pattern is used to help users find information quickly within an app. Adding search suggestions provides them with past searches and search suggestions.

## Behavior and Interaction

A search is shown as a persistent search or expandable search. It is usually accessed from the top-level user navigation and is used to find information that is buried deep within an app’s information architecture.

### Activation

When the user taps on the search icon, the text field activates, displaying the blinking cursor along with the keyboard and a search suggestion that shows under the search bar.

### Input

As the user types, search suggestions are further refined to reflect the user’s keyboard inputs.

### Results

When the user enters a query or selects one of the search suggestions, they are taken to the search results.

*Animation · Expandable search flow (image omitted)* <!-- offline: ../../../media/search-pattern-02-e1c58461.gif -->

*Expandable search flow*

### Search Suggestions

Display a list of search suggestions when the search bar is activated.

#### Past Searches

Before the user begins typing, a list of past searches displays on search suggestions.

#### Input

As the user begins typing, the search suggestion dialog displays a list of possible suggested results based on what the user’s inputs.

#### Navigation

Tapping on one of the suggestions navigates to that item detail. If the user taps on the back arrow, they are taken back to the default view.

*Animation · Expandable search showing search suggestions (image omitted)* <!-- offline: ../../../media/search-pattern-03-4a464d42.gif -->

*Expandable search showing search suggestions*

## Resources

Development: [FioriSearchView](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/fiori-search-ui.html)

SAP Fiori for iOS: [Search Bar](https://www.sap.com/design-system/fiori-design-ios/components/navigation-and-search/search-bar)

Material Design: [Search](https://material.io/design/navigation/search.html)

Related Components/Patterns: [Search (UI Component)](search.md)
