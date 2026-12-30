# Navigation Bar

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/navigation-bar) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/navigation-bar/usage)

Component: FioriNavigationBar

**Information**

**Material Design 3 Standard Component**
Refer to the [Material 3 Navigation Bar](https://m3.material.io/components/navigation-bar/overview) guideline article provided by the Android operating system. Our design guideline serves as an extension, offering further details about specific topics.

## Intro

A navigation bar provides fast access to two to five core destinations in an app.

*Intro 1 (image omitted)* <!-- offline: ../../../media/navigation-bar-01-6bf37567.png -->

*Navigation bar with four destinations*

## Usage

**Do**

Use the navigation bar for two to five core destinations.

**Don't**

Don’t use the navigation bar if there is only one destination or if there are more than five, use the navigation rail instead.

**Top tips**

- Use a navigation bar with vertical navigation items for compact window size classes.
- Use a navigation bar with horizontal navigation items for medium window size classes.
- Keep the title of destinations short and concise.
- Avoid wrapping, truncating, or shrinking text.

## States

States visually indicate the status of a component or interactive element and follow the Material Design 3 standard. Keyboard focus extends the M3 standard by highlighting the focused element with an outline.

*States 2 (image omitted)* <!-- offline: ../../../media/navigation-bar-02-9a6a648f.png -->

*Navigation bar container with vertical configuration (top) and horizontal configuration (bottom)*

## Adaptive Design

On compact windows, the navigation bar uses 100% of the screen width and vertical navigation items are equally distributed across the navigation bar.

On medium windows, we recommend using a horizontal layout of the navigation items and aligning the destinations centered in the navigation bar with outer margins. When transitioning from a small screen to a large screen, a navigation bar transforms into a navigation rail, providing the same features that are better suited for larger displays.

*Adaptive Design 3 (image omitted)* <!-- offline: ../../../media/navigation-bar-03-bf84ca06.png -->

*Horizontal navigation items centered with margins on the edges*

## Best Practices

M3 standard components should follow Horizon’s tonal theme, typography, and iconography.

### Navigation Bar Items

#### Vertically Oriented Navigation Items

In a vertical layout, the icon and label are stacked on top of each other.

**Navigation Bar Container**
Container: Color Surface Container

*Vertically Oriented Navigation Items 4 (image omitted)* <!-- offline: ../../../media/navigation-bar-04-6cc358e0.png -->

*Navigation bar in a vertical layout*

**A. Selected Vertical Navigation Item**

Icon: Fiori icon filled, color On Secondary Container
Label: Text Caption 2, color Secondary
Indicator: Color Secondary Container

**B. Unselected Vertical Navigation Item**

Icon: Fiori icon outlined, color On Surface Variant
Label: Text Caption 2, color On Surface Variant
Badge: Text Caption 2, text color On Negative, container color Negative

*Vertically Oriented Navigation Items 5 (image omitted)* <!-- offline: ../../../media/navigation-bar-05-cf7848e3.png -->

*Properties of vertical navigation bar items*

#### Horizontally Oriented Navigation Items

In a horizontal layout, the icon and label are positioned side by side.

**Navigation Bar Container**
Container: Color Surface Container

*Horizontally Oriented Navigation Items 6 (image omitted)* <!-- offline: ../../../media/navigation-bar-06-530d2b09.png -->

*Navigation bar in a horizontal layout*

**A. Selected Horizontal Navigation Item**

Icon: Fiori icon filled, color On Secondary Container
Label: Text Caption 2, color On Secondary Container
Indicator: Color Secondary Container

**B. Unselected Horizontal Navigation Item**

Icon: Fiori icon outlined, color On Surface Variant
Label: Text Caption 2, color On Surface Variant
Badge: Text Caption 2, text color On Negative, container color Negative

*Horizontally Oriented Navigation Items 7 (image omitted)* <!-- offline: ../../../media/navigation-bar-07-77133356.png -->

*Properties of horizontal navigation bar items*

## Resources

Development: [FioriNavigationBar](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/navigation-bar-rail-jc.html), [BottomNavigationView](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/navigation-bar.html)

SAP Fiori for iOS: [Tab Bar](https://www.sap.com/design-system/fiori-design-ios/components/navigation-and-search/tab-bar)

Material Design: [Navigation Bar](https://m3.material.io/components/navigation-bar/overview)
