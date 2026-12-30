# Layout Basics

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/foundations/adaptive-layout/layout-basics)

## Density-Independent Pixels (dp)

SAP Fiori for Android uses a [system of pixel units (dp)](https://m2.material.io/design/layout/pixel-density.html#pixel-density-on-android) that allows for a design to scale to screens with different pixel densities. The UI therefore adapts to various device displays regardless of pixel density.

## Increment System

SAP Fiori for Android layouts are designed in increments of 4dp and 8dp for smaller elements for scalability purposes. Using an incremental system allows for all measurements in a design to be predictable and easier to scale when designing on multiple devices.

*The 4dp/8dp incremental system enables a variety of spacing options from 4dp to 52dp (image omitted)* <!-- offline: ../../../media/layout-basics-01-9309a4ee.png -->

*The 4dp/8dp incremental system enables a variety of spacing options from 4dp to 52dp*

## Spacing

### Margins and Padding

[Margins](https://m3.material.io/foundations/layout/understanding-layout/spacing#0678ba2e-1bce-49b8-8591-e471d6417011) are the spaces between the left/right window edge and the component. Typically, these margins are set to 16dp or 24dp, depending on the window size. For larger window size classes, margins can be adjusted more flexibly to improve legibility, similar to the design element of letterboxing.

Padding is the horizontal or vertical space between elements within a component. Padding ensures consistency and allows for easy scalability.
The padding between elements within a component should add up to an increment of 4dp. This height affects the overall vertical layout.

*Compact screen size with 16dp margins (left) and medium/expanded screen size with 24dp margins (right) (image omitted)* <!-- offline: ../../../media/layout-basics-02-b9d661f0.png -->

*Compact screen size with 16dp margins (left) and medium/expanded screen size with 24dp margins (right)*

### Spacers

In a layout, a [spacer](https://m3.material.io/foundations/layout/understanding-layout/spacing#3154fee7-9ae2-4da8-ba65-ddaf265d5638) is the space between two panes. Spacers are 24dp wide and can have a drag handle to adjust the size and position of the panes. The touch target of the handle slightly extends over the panes.

*Medium/expanded size with a spacer of 24dp to separate the panes (image omitted)* <!-- offline: ../../../media/layout-basics-03-7ecd2320.png -->

*Medium/expanded size with a spacer of 24dp to separate the panes*

## Adaptive Color

In adaptive layouts, color plays a significant role. The bars at the top and bottom edges of the screen derive their colors from adjacent components. For example, the status bar takes on the color of the top app bar. In the resting state, the top app bar shares the same color as the surface, and so does the status bar. Upon scrolling, the color of the top app bar changes, and the status bar updates its color accordingly. If no component is adjacent to the status bar and system bar, they remain transparent, allowing the underlying surface and content to show through.

*Adaptive Color 4 (image omitted)* <!-- offline: ../../../media/layout-basics-04-542646b3.png -->

*(From left to right) Two positive examples showing how the status and system bar adapt their colors to match adjacent components and one negative example where the bars ignore the surrounding components*

On split screens, there can be two status bars A and B, for example, on foldable devices in multi-window mode.

*Adaptive Color 5 (image omitted)* <!-- offline: ../../../media/layout-basics-05-f2749e39.png -->

*Two status bars on a foldable device side by side in portrait mode (left) and one status bar in landscape mode (right)*

## Parts of Layout

For a seamless transition between different window size classes and to provide the user with better orientation, three regions play an important part:

- App Bar
- Body
- Navigation

*Schematics illustrating the three main UI regions: app bar (A), body (B), and navigation (C) (image omitted)* <!-- offline: ../../../media/layout-basics-06-1fe1b99c.png -->

*Schematics illustrating the three main UI regions: app bar (A), body (B), and navigation (C)*

### App Logo

If an application has five or fewer navigation targets, the app logo can be featured as the leading element in the top app bar. We suggest displaying the app logo only on the home screen.

*App Logo 7 (image omitted)* <!-- offline: ../../../media/layout-basics-07-fce557c8.png -->

*App logo in top app bar*

If there are more than five primary destinations or secondary/tertiary navigation targets, the app logo is replaced by the menu icon as the leading element in the top app bar to prioritize functionality. The app logo is then displayed in the modal drawer.

*Animation · App Logo 8 (image omitted)* <!-- offline: ../../../media/layout-basics-08-55ff2ffb.gif -->

*Interaction of app logo moving to the navigation drawer*

## Touch Target

Accessibility is key when designing the spacing of interactive elements. It’s essential to provide sufficient space to place elements, aiming for a minimum touch target size of 48dp x 48dp with 8dp padding between multiple touch targets.

*48dp x 48dp touch targets (image omitted)* <!-- offline: ../../../media/layout-basics-09-253ff011.png -->

*48dp x 48dp touch targets*

## Resources

Material Design 3: [Understanding Layout](https://m3.material.io/foundations/layout/understanding-layout/overview), [Applying Layout](https://m3.material.io/foundations/layout/applying-layout/window-size-classes)
