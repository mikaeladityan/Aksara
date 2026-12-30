# Adaptive Behavior and Navigation

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/foundations/adaptive-layout/adaptive-behavior-and-navigation)

## Navigation Components

The navigation region holds the primary navigation components such as:

- Navigation Bar
- Navigation Rail
- Navigation Drawer

These components help users to navigate between destinations within the app and access important actions. The adaptive navigation feature dynamically swaps out navigation components during runtime as the window sizes change. The [scaffolding automation provided by Android](https://developer.android.com/develop/ui/compose/layouts/adaptive/build-adaptive-navigation) automatically adjusts the standard M3 navigation components to fit the relevant breakpoints.

*Schematics illustrating the swapping behavior of the navigation components (image omitted)* <!-- offline: ../../../media/adaptive-behavior-and-navigation-01-091fd28f.png -->

*Schematics illustrating the swapping behavior of the navigation components*

## Dialogs

[Dialogs](../../components/system-components/dialogs.md) are a type of modal that are used to provide high priority information, display critical information, or ask for specific user actions or decisions. They prompt the user to react and interrupt the process of the application. It is recommended that dialogs have a clear and specific purpose, such as confirming an action or communicating critical details to the user. Dialogs should only be implemented when necessary to avoid disrupting the user experience. Additionally, dialogs should be responsive, adapting to different screen sizes and orientations to provide a consistent experience across devices.

## Resources

Development: [About Adaptive Layouts,](https://developer.android.com/develop/ui/compose/layouts/adaptive) [Design for Large Screens,](https://developer.android.com/design/ui/large-screens) [Get Started with Large Screens](https://developer.android.com/guide/topics/large-screens)

Material Design: [Layout](https://m3.material.io/foundations/layout/understanding-layout/overview)
