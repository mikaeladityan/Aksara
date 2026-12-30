# Side Navigation

The side navigation component provides a vertical menu that allows users to access different sections or pages of an application. It can be opened via the hamburger menu in the shell bar.

## Intro

The side navigation component provides a vertical menu that lets users open applications or modules in your product. It can be implemented as an embedded panel or as an overlay. In embedded mode, the navigation can be expanded or collapsed using the side navigation button. In overlay mode, the button opens the navigation as an overlay.

The side navigation includes an optional search field that lets users quickly find navigation items without manually expanding sections.

*Image: Decorative background image*

Side navigation in embedded mode (left – expanded, center – collapsed) and overlay mode (right)

## When to Use

**Do**

Use side navigation:

- As the main navigation paradigm across the application, to navigate to multiple targets.

**Don't**

Don't use side navigation:

- For structuring the application layout or implementing application-specific logic.
- If your product has only a single navigation target.
- In a combination of embedded and overlay modes. Use either of them.

**Top tip:**

- Use the side navigation in embedded mode for easier discovery.
- Label each navigation item clearly and keep the text short to avoid wrapping.
- Group related items for quick access to information.
- We recommend using only one action button in the side navigation footer, focusing on the most essential task. Don't nest elements in the footer area.
- The first element must be called "Home" and linked to the entry page.

## Anatomy

*Image: Anatomy of the side navigation*

1. **Search (optional)**: The search field is positioned at the top of the side navigation and remains sticky as you scroll.
2. **Main navigation area:** This area contains primary navigation elements, including navigation groups (4), navigation list items (3, 5), and navigation child items (6). It has its own scrolling area.
3. **Bottom navigation area (optional):** The bottom navigation area remains fixed and always visible, independent of the main navigation scroll. A divider visually separates it from the navigation content. This area provides access to a primary action through a quick action button and offers entry points to key areas of the product. Limit the number of elements to a maximum of four: one quick action button and up to three navigation list items. For phone-first use cases, limit the number of elements to one: either an action button or a list item.
4. **Navigation group:** The side navigation supports up to three levels of nested items. The navigation group is the topmost, non-navigable, text-only level grouping. It can be expanded or collapsed to show or hide its nested navigation list items (which may further contain nested child items). When the side navigation is collapsed, navigation groups are hidden and indicated only by visual spacing.
5. **Navigation item:** A navigation list item consists of text and an icon and may optionally have a navigation target.\
   a. **Without nested navigation elements:** A navigation item without nested child items always has a navigation target. In collapsed mode, only the icon is displayed.\
   b. **With nested navigation elements:** A navigation item with nested navigation subitems, which can be collapsed or expanded.
6. **Navigation child item:** A navigation child item is nested within a navigation item and typically displays text only. If the child item opens an external link, an arrow (:icon-arrow-right) appears on the right to indicate that it is an external link.
7. **Quick action button (optional):** The quick action button lets users access the most common tasks quickly. The button must always be placed at the top of the bottom navigation area.
8. **External link (optional):** A navigation item with an external link that opens in a new tab or window, outside of the current application. External link is indicated by the right arrow icon (:icon-arrow-right) on the right.
9. **Child items in collapsed mode**: When the side navigation is collapsed, the child items appear in a popover.
10. **Overflow in collapsed mode:** When there isn't enough space in the main navigation area while in collapsed mode, the remaining navigation items are moved into a popover menu. If a navigation item contains child items, they are displayed in a cascaded menu.
11. **Overlay mode:** Displays the expanded side navigation as a popover. In this mode, selecting the side navigation button closes the popover instead of collapsing the navigation.
12. **Tag (optional)**: A non-interactive tag on a navigation item or child item that shows contextual information at a glance, such as a feature or product lifecycle status, app IDs like transaction codes, or a classification.

## Behavior and Interaction

### Embedded Mode

In embedded mode, the side navigation button expands or collapses the panel.

Expanding and collapsing the side navigation in embedded mode

### Overlay Mode

In overlay mode, the side navigation button opens and closes the popover. When a navigation item is selected, the popover closes.

Opening the side navigation in overlay mode

### Navigation Elements

When users trigger a navigation group, it expands to reveal its navigation items. The side navigation supports up to three levels. If there are more items than fit in the area, a scroll bar appears. The fixed footer always stays in place.

Expanding navigation groups and navigation items

Expanded mode: Navigation element interaction, selection indication, and collapsing

In collapsed mode, the child items appear in a popover.

Collapsed mode: Navigation element interaction, selection indication

In collapsed mode, navigation elements move into the overflow area when space is limited. If a navigation item in the overflow area contains child items, they are displayed in a cascaded menu.

Selecting an overflow element brings its parent navigation element into view above the overflow button.

Embedded mode – collapsed state overflow

**A:** When selecting an item from overflow in collapsed mode, it moves from the overflow area into the visible area after selection.

**Hint:**

For navigation elements with a navigation target, use the native href attribute instead of JavaScript click handlers. This enables standard browser functionality such as opening links in a new tab or window via the context menu or keyboard shortcuts.

### Search

The search field in the side navigation lets users quickly find navigation items without manually expanding sections.

The search is available in embedded (expanded) and overlay-only modes, and it remains sticky on scroll. It is not available when the side navigation is in its collapsed (icon-only) state.

*Image: Shows the side navigation with the search bar at the top in expanded an overlay modes, but without the search bar in collapsed, icon-only mode.*

Search in embedded (expanded, collapsed) and overlay modes

As the user types in the search field, the navigation list updates dynamically using live search. The results are returned in the same order as they appear in the navigation.

*Image: Shows how the side navigation is filtered when the user starts entering a search string.*

Results returned through fuzzy or semantic matching are displayed under their respective parent items but are not highlighted, indicating that they are related but not exact matches.

*Image: Shows how the search results are displayed when the fuzzy search is enabled*

Search results when fuzzy search is enabled

When no navigation items match the entered query, a message is displayed.

*Image: No results found*

No results

### Tags

You can add a tag to a navigation list item or child item to show contextual information at a glance, such as a lifecycle status, an app ID, or a classification. The tag appears to the right of the item label and moves to the second line when the available space is insufficient.

*Image: A side navigation menu showing tags at two levels: a "Beta" tag on the "Leads" navigation item, and an "Experimental" tag on the "Team Pipeline" child item.*

Tags in navigation elements

Do

- Keep tag labels short.
- Use colors consistently across the application so users can learn to associate colors with meanings.
- Use tags to communicate distinct, useful information.
- Use the recommended color convention for tags whenever possible for consistency

Don't

- Use tags as interactive controls. Tags are read-only labels.
- Use tags to replace icons or navigation indicators that already convey state.
- Use more than one tag per navigation item.
- Use an icon in the tag.

#### Usage Guidelines

Semantic category: **Informational**

Examples: New, Updated, Featured

*Image: Blue tags with labels: New, Updated, Featured*

Semantic category: **Pre-release**

Examples: Alpha, Beta, Preview, Experimental, Canary, Nightly

*Image: Pink and purple tags Beta, Experimental, Canary and pink tags Alpha, Experimental*

Semantic category: **Success and availability**

Examples: Live, Active, Production

*Image: Green tags with labels: Live, Active, Production*

Semantic category: **Warning**

Examples: Deprecating, Retiring

*Image: Orange tags with labels: Deprecated, Retiring*

Semantic category: **Metadata**

Examples: App IDs, Legacy, Department, Region

*Image: Gray tags with labels for App ID, Department, Region, Legacy*

Semantic category: **Maintenance and retirement**

Examples: Retired, Maintenance, Sunset

*Image: Transparent tags with labels Retired, Sunset, and Maintenance*

**Hint:**

For web components, use ui5-tag with design="Set2" and  hide-state-icon.

## Responsiveness

**Guideline:**

For phone-first use cases, always limit the bottom navigation area to one element: either an action button or a list item.

### Embedded Mode

In embedded mode, the side navigation remains embedded across all screen sizes until it reaches the breakpoint at 600px (or size S).

Responsiveness for screen sizes up to size M

Users can choose to collapse the side navigation using the side navigation button.

Expanded and collapsed modes in embedded mode

On size S (600px) for non-touch devices, and on phones, it switches to a full-screen slide-in overlay over the content area. The side navigation will be hidden and can be opened using the side navigation button. On phones, the side navigation is displayed in full-screen mode over the content area, regardless of device orientation.

Side navigation on size S and phones

### Overlay-Only Mode

On the web and tablets, the side navigation appears as a responsive popover for all sizes. It follows the responsive behavior of the responsive popover control.

Overlay mode – in web and tablets

When navigation items are expanded, the overlay grows in height to display the expanded content. If there is more content than the popover's height, a scrollbar appears, and the fixed footer remains at the bottom of the popover.

Overlay mode – popover height and scrollbar

On phones, side navigation always appears as a full-screen dialog.

### Search

On phones, in portrait and landscape modes, the fixed footer remains fixed until the search field is tapped. As soon as the user taps on the search field, the fixed footer becomes part of the main navigation list, and the phone keyboard appears.

*Image: Shows the search flow on a phone. After tapping the search field, the phone keyboard appears.*

Search interaction on phones

## Wrapping and Truncation

### Expanded Mode

In expanded mode, text wraps by default to prevent truncation. To maintain readability and visual consistency, keep navigation labels concise and meaningful. Ensure translated labels fit within a maximum of two lines whenever possible.

In navigation and child items, tag labels don’t truncate. When a tag label exceeds the available space next to the navigation item label, it moves to a new line below the list item text. If it still doesn’t fit on one line, the text wraps. To prevent excessive growth in navigation item height and preserve layout consistency, keep tag labels short and concise.

*Image: Text wrapping behavior in side navigation expanded mode, shown across four navigation types: navigation groups (A), one-click list items (B), two-click list items (C), and child items (D).*

Wrapping in expanded mode

**A: Navigation groups**\
**B: One-click list items**\
**C: Two-click list items**\
**D: Child items**

### Collapsed Mode

In collapsed mode, the menu width grows with the text length. In the hover state, tag text truncates if the width exceeds 96px. If the menu or overflow popover extends to the full screen width, the text truncates and the tag text wraps.

*Image: Collapsed mode behavior in two examples: tag text truncating in the hover state (A), and the menu width growing with text length in the overflow popover (B).*

Collapsed mode: Tag on hover

**A: Tag text truncation in the hover state\
B: Menu width growing with text length**

*Image: Collapsed side navigation with "Contacts" selected, showing an "Updated" tag. A child popover opens to the right, listing "Customers," "Sales Executives," and "Company Contacts," which has a long tag label reading "User and Account Management for Global Enterprises.*

Collapsed mode: Tag in overflow popover

### Quick Action

Quick actions follow the visual appearance and behavior of buttons. Because the side navigation has a fixed width, long labels may be truncated. Use short, concise labels across all supported languages. When truncation occurs, provide a tooltip to show the full label. A custom tooltip is recommended. For additional guidance, see [Button](button.md).

*Image: A quick action button in the hover state with the label truncated to "Button with a long long long lon..." A tooltip to the right reveals the full label: "Button with a long long long long text.*

Truncated quick action label and tooltip

## Related Links

#### Guidelines

**Components**\
[Shell Bar](shell-bar.md)
