# Search

A search is a means of accessing information quickly.

## Intro

A search is a means of accessing information quickly. If an amount of data is too large for users to find something just by scanning through it, you should consider providing a search function.

*Image: Search field*

## Usage

Use a search field (sap.m.SearchField) if you want to enable users to enter text to search for information. The search field is also the control of choice for filtering down a given amount of information.

## Responsiveness

When suggestions are turned on, the suggestion list displays differently depending on the device type.

### Size S (Smart Phones)

Clicking the search field opens a new full screen dialog in which items can be selected from a list of suggestions.

*Image: Size S*

### Size M (Tablets)

Suggestions are shown below the search field.

*Image: Size M*

### Size L (Desktops)

Suggestions are shown below the search field.

*Image: Size L*

## Types

SAP Fiori comes with two different search types.

1. The **manual search** is triggered explicitly after the user enters text in the search field and clicks the *Search* button or presses the *Enter* key.
2. The **live search** (also known as “incremental search” or “search-as-you-type”) is triggered by each character that the user enters or deletes. There is a default delay of 400 ms before sending the search data to the back end. This ensures better performance and optimizes user experience.

Queries that are entered are used to search the back-end data for term matches (not case-sensitive). While a live search uses a “contains” approach, a manual search uses a “starts with” approach. “Contains” means that the result needs to match the query only partly to be a valid result. “Starts with” means that full terms of the result need to start with the entered query to be visualized.

## Layout

The **search input field** (or search box) consists of two parts:

1. The text input, which is left-aligned. Initially, the field shows a placeholder (*Search*). As soon as the user enters a character, this prompt text disappears. It appears again if the user deletes the entry.
2. If a manual search is to be implemented, a search button with a magnifier icon is placed on the right side of this input control. The user clicks this button to trigger the search. In live searches, the magnifier icon is also placed here, but it functions more like an additional indicator to signify that this is a search input field. It also functions as an explicit search button if the user wants to search again for a query that has already been entered.

All item attributes defined by the app development team are searched. When the results are displayed, the **items found** do not necessarily have to show the attribute through which the item was found. The results are displayed in the same list that contained the original item set. Initial grouping and the order of the list are not affected by the search.

When the [flexible column layout](../page-types/page-layouts/flexible-column-layout.md) is used to show a list-detail relationship, the search field appears at the top of the list. In full screen mode, the search field is placed at the top of the page.

## Behavior and Interaction

### Entering a Search Term

Search terms can be entered easily into the input field. The search box then displays all full-text search terms. There is no line break and no truncation if the query is longer than the input field. Results might also be displayed that do not match the query in their title or subtitle. This might be because details can also be searched for. The user can see the matching terms in the specific details section.

### Deleting a Search Term

The user can click the “X” icon ( :icon-decline) button to remove the text from the field. In the case of the live search, this also resets the search. In a manual search, deleting the search term and then triggering the search resets the search results.

### Refreshing

If the *Refresh* button is available, the user can update the list without triggering a new search. This is usually needed when backend data changes quickly and often.

If the currently selected item is no longer available after the list has been refreshed, the next item in the line is selected. If no next item is available, the first item in the line should be selected next.

*Image: Search field with 'Refresh' button*

On mobile phones and tablets, the *Refresh* icon is not visible in the search field. In this case, *Pull Down to Refresh* is used instead. The *Pull Down to Refresh* arrow icon is animated and spins to signal that the user should release it.

#### Pull to Refresh on a touch device

**Info:**

For information on how to manage leading and trailing white space (blanks) when copying and pasting text into input controls, please see [removing leading and trailing white space](../foundations/best-practices/ui-elements/formatting/leading-trailing-blank-removal.md).

## Properties

The following methods are important.

For the live search:

- **attachLiveChange**(oData *?*, fnFunction, oListener *?*) Attach event handler fnFunction to the liveChange event of this sap.m.SearchField.
- **detachLiveChange**(fnFunction, oListener) Detach event handler fnFunction from the liveChange event of this sap.m.SearchField.
- **fireLiveChange**(mArguments *?*) Fire liveChange event to attached listeners.

For the manual search:

- **attachSearch**(oData *?*, fnFunction, oListener *?*) Attach event handler fnFunction to the search event of this sap.m.SearchField.
- **detachSearch**(fnFunction, oListener) Detach event handler fnFunction from the search event of this sap.m.SearchField.
- **fireSearch**(mArguments *?*) Fire search event to attached listeners.

If a *Refresh* button is needed:

- **getShowRefreshButton**() Getter for property showRefreshButton.
- **setShowRefreshButton**(bShowRefreshButton) Setter for property showRefreshButton.

To show the *Search* button:

- **getShowSearchButton**() Getter for property showSearchButton.
- **setShowSearchButton**(bShowSearchButton) Setter for property showSearchButton.

To ensure the focus is set to input:

- **setSelectOnFocus**(bSelectOnFocus) Setter for property selectOnFocus.

If the search is triggered automatically when the value of the field is changed (unlike the liveChange event, the change event is not fired for each key press):

- **attachChange**(oData *?*, fnFunction, oListener *?*) Attach event handler fnFunction to the change event of this sap.m.SearchField.
- **detachChange**(fnFunction, oListener) Detach event handler fnFunction from the change event of this sap.m.SearchField.
- **fireChange**(mArguments *?*) Fire change event to attached listeners.

## Guidelines

- Implement the live search whenever possible.
- Use a manual search only if the amount of data is too large and if your app would otherwise run into performance issues.
- Show an appropriate prompt text:*Search* if queries are sent to all connected services, or *Search In:* if the search is limited to a certain source or providing service.

## Resources

#### Elements and Controls

- [Input Field](input-field.md) (guidelines)
- [Button](button.md) (guidelines)
- [Flexible Column Layout](../page-types/page-layouts/flexible-column-layout.md) (guidelines)
- Split Screen (guidelines)
- Full Screen (guidelines)
- Enterprise Search (guidelines)
- [Cozy/Compact](../foundations/visual/cozy-compact.md) (guidelines)
