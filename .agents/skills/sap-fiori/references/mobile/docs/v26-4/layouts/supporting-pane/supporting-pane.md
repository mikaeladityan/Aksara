# Supporting Pane

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/layouts/supporting-pane/supporting-pane)

**Information**

**Material Design 3 Standard Component**
Refer to the [Material 3 Supporting Pane guideline article](https://m3.material.io/components/search/overview) provided by the Android operating system. Our design guideline serves as an extension, offering further details about specific topics. Technical reference:

- [Build a supporting pane layout](https://developer.android.com/develop/ui/compose/layouts/adaptive/build-a-supporting-pane-layout?hl=en)
- [Supporting Pane](https://developer.android.com/develop/ui/compose/layouts/adaptive/canonical-layouts#supporting_pane)

In the Adaptive Layouts Toolkit, you can find templates and examples of use cases for the M3 standard component. You can duplicate these using the Tonal Horizon theme to craft your own designs.

## Intro

The supporting pane layout is a canonical layout type used to display a secondary pane that supports the main/focus pane on the screen. The supporting pane is typically positioned adjacent to the main pane, offering a seamless and accessible way for users to access additional information or functionality.

*Supporting pane layout side by side on expanded window size (left) and supporting pane displayed as bottom sheet in compact and medium window sizes*

## Usage

**Do**

Use the supporting pane to:

- Display additional information, options, or actions related to the main content, for example, sort and filter settings.
- Allow users to access supplemental details or perform related tasks without leaving the current context, for example, for inventory management, where items are added, updated, or removed in the main pane, while the supporting pane offers a real-time summary of stock levels.

**Don’t**

Don’t use a supporting pane layout for parent-child information architecture.

**Top tips**

Each pane in a supporting pane layout should include a top app bar to ensure actions are linked directly to specific areas, enhancing user understanding and maintaining a smooth experience.

*Supporting pane layout including object details with comments, gallery/product catalogue with additional information*

## Anatomy

**Information**

In Android, navigation components, which are part of the navigation suite scaffold, are not classified as panes. Instead, areas are content-related and the navigation is considered separately.

**A. Main Pane**

The main pane displays the primary content and takes up two thirds of the screen.

**B. Detail Pane**

The supporting pane is the secondary pane displaying content that supports the primary content. The pane takes up the remaining space on the right or left side of the screen.

*Schematics of a supporting pane layout in expanded window size*

## Behavior and Interaction

In the initial state, only the main pane is visible.

### Navigation within Supporting Pane

Tapping an item in the main pane or an icon button in the top app bar of the main pane opens the supporting pane. The icon button in the top app bar should show a selected/pressed state to indicate that the supporting pane is open. Users can dismiss a supporting pane by either using the “Close” icon in the top app bar of the supporting pane or by tapping on the icon that opens the pane. In compact window sizes showing a stacked navigation, users can use the “Back” icon button to navigate.

*Displaying secondary information of a card in the supporting pane including further navigation within the pane*

## Adaptive Design

**Information**

The layout can be reset for each view. You can start with a supporting pane layout, and, depending on the use case, the next navigation target might display a list-detail layout.

To automatically adapt the layout to different window size classes, Android provides a [supporting pane scaffold](https://developer.android.com/develop/ui/compose/layouts/adaptive/build-a-supporting-pane-layout#extract_pane_composables) that manages the positioning of panes.

In **expanded and large window sizes,** the supporting pane opens on either the left or right side of the main pane.

In **medium** and compact window sizes, the default behavior of the supporting pane is a push navigation.

### Custom Implementation for Medium Window Sizes

For medium window sizes, you can implement a custom logic by using a bottom sheet or placing the supporting pane below the main pane, for example, if you want to display information in a compact way, such as cards or comments in a scrollable, horizontal pane.

## Resources

Development:

Related Components/Patterns: [Canonical Layouts](../../foundations/adaptive-layout/canonical-layouts.md), [Create](../../patterns/create.md), [Search](../../patterns/search-pattern.md)
