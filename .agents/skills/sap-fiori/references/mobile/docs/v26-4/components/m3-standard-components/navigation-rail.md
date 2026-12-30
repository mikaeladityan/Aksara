# Navigation Rail

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/navigation-rail) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/navigation-rail/usage)

Component: FioriNavigationRail

**Information**

**Material Design 3 Standard Component**
Refer to the [Material 3 Navigation Rail](https://m3.material.io/components/navigation-rail/overview) guideline article provided by the Android operating system. Our design guideline serves as an extension, offering further details about specific topics.

## Intro

A navigation rail provides top-level navigation to three to seven core destinations in an app, along with an optional floating action button (FAB).

In Material 3 Expressive, the navigation rail has been redesigned to include a collapsed and expanded version, with the expanded version replacing the navigation drawer.

*Intro 1 (image omitted)* <!-- offline: ../../../media/navigation-rail-01-33337bd6.png -->

*Navigation rail with five destinations*

## Usage

**Do**

Use a navigation rail to display and switch between three to seven main destinations on medium, expanded, large and extra-large screens.

**Don't**

- Don’t use a standard navigation rail on compact screens, use a navigation bar or a modal navigation rail instead.
- Don’t use a navigation rail if there are fewer than three destinations to display. Instead, use tabs.
- Don’t use the collapsed navigation rail if there are more than seven destinations; use the expanded navigation rail.

**Top tips**

- Consider different window size classes when choosing a navigation component.
- Display each destination with an icon and label.
- Keep the label of destinations short and concise.
- Don’t truncate or shrink text.
- Avoid text wrapping over more than two lines.
- Place secondary destinations in the expanded navigation rail.
- Position the rail in the same place across all screens of an app.
- When adding a logo to the navigation rail header, don’t use it as a button or as the menu icon for toggling between collapsed and expanded navigation rails.

## Anatomy

For more details about the [anatomy of the navigation rail](https://m3.material.io/components/navigation-rail/guidelines#b51e4558-351f-4368-af8d-bbf1f63f68b4), refer to the M3 guidelines.

**A. Logo (Optional)**

The header of the navigation rail can accommodate a logo above the optional menu icon and FAB.

*Anatomy 2 (image omitted)* <!-- offline: ../../../media/navigation-rail-02-98a624f6.png -->

*Logo placement in the navigation rail*

**Information**

We recommended placing the profile in the app bar instead of the navigation rail.

## States

States visually indicate the status of a component or interactive element and follow the Material Design 3 standard. Keyboard focus extends the M3 standard by highlighting the focused element with an outline.

*States 3 (image omitted)* <!-- offline: ../../../media/navigation-rail-03-7c80eed1.png -->

*Focus state showing the visual extension in the collapsed navigation rail (left) and the expanded navigation rail (right)*

## Variations

Navigation rails come in two variations: collapsed and expanded, allowing users to switch by tapping on the menu button.

**A. Collapsed Navigation Rail**
The collapsed navigation rail is placed along the leading edge of the window and should contain three to seven navigation items, remaining always visible.

**B. Expanded Navigation Rail**
The expanded navigation rail, accessible via a menu icon, can be configured as either standard or modal. The standard setup is next to body content, ideal for spacious layouts, while the modal configuration overlaps the content, suitable for limited spaces or products with numerous navigation items. It reveals destinations that are not visible in the collapsed state.

*Variations 4 (image omitted)* <!-- offline: ../../../media/navigation-rail-04-1d540f5d.png -->

*Collapsed navigation rail (left) and expanded navigation rail (right)*

## Adaptive Design

The navigation rail is optimized for medium, expanded, and larger screens. For compact screens, we recommend using the navigation bar.

In adaptive layouts, it is best to keep the navigation rail outside of panes, along the leading edge of the screen. When hidden, body content can fill the space, provided the menu icon is accessible.

*Adaptive Design 5 (image omitted)* <!-- offline: ../../../media/navigation-rail-05-a664fc82.png -->

*Schematics illustrating the alignment of the collapsed and expanded navigation rail with panes*

## Best Practices

M3 standard components should follow Horizon’s tonal theme, typography, and iconography

### Configuration for Navigation Rail Items

#### Vertically Oriented Navigation Items

A vertical layout displays the icon and label stacked on top of each other.

Apply the following settings for selected and unselected navigation items.

**A. Selected Navigation Item**

Icon: Fiori icon filled, color On Secondary
Container Label: Text Caption 2, color Secondary
Indicator: Color Secondary Container

**B. Unselected Navigation Item**

Icon: Fiori icon outlined, color On Surface
Variant Label: Text Caption 2, color On Surface Variant
Badge: Text Caption 2, text color On Negative, container color Negative

*Vertically Oriented Navigation Items 6 (image omitted)* <!-- offline: ../../../media/navigation-rail-06-400eb112.png -->

*Properties of collapsed rail items*

#### Horizontally Oriented Navigation Items

In a horizontal layout, the icon and label are positioned side by side.

Apply the following settings for selected and unselected navigation items.

**A. Selected Navigation Item**

Icon: Fiori icon filled, color On Secondary Container Label: Text Subtitle 3, color On Secondary Container
Indicator: Color Secondary Container

**B. Unselected Navigation Item**

Icon: Fiori icon outlined, color On Surface Variant Label: Text Subtitle 3, color On Surface Variant
Badge: Text Caption 2, text color On Negative, container color Negative

*Horizontally Oriented Navigation Items 7 (image omitted)* <!-- offline: ../../../media/navigation-rail-07-f23d78ad.png -->

*Properties of expanded rail items*

#### Menu and Collapse Action

The menu icon opens the expanded navigation rail, while the “Collapse” icon closes the navigation rail.

Apply the following settings for the menu and “Collapse” icon.

**A. Menu - Open Expanded Navigation Rail**

Icon: Fiori icon, color On Surface Variant

**B. Collapse - Close Expanded Navigation Rail**

Icon: Fiori icon, color On Surface Variant

*Menu and Collapse Action 8 (image omitted)* <!-- offline: ../../../media/navigation-rail-08-3120da62.png -->

*Menu (top) and “collapse” icon (bottom)*

#### FAB

Display the floating action button (FAB) in the collapsed navigation rail. In the expanded navigation rail, use the extended FAB.

Apply the following settings for the FAB.

**A. FAB**

Icon: Fiori icon, On Primary Container color
Container: Primary Container color

**B. Extended FAB**

Icon: Fiori icon, On Primary Container color
Label: Text Button, On Primary Container color
Container: Primary Container color

*FAB 9 (image omitted)* <!-- offline: ../../../media/navigation-rail-09-f9f00341.png -->

*FAB (top) and extended FAB (bottom)*

## Resources

Development: [FioriNavigationRail](https://developer.android.com/develop/ui/compose/components/navigation-rail)

SAP Fiori for iOS: [Sidebar](https://www.sap.com/design-system/fiori-design-ios/components/navigation-and-search/sidebar)

Material Design: [Navigation Rail](https://m3.material.io/components/navigation-rail/overview)
