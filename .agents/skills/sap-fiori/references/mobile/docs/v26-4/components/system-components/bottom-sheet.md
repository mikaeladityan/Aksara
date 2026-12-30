# Bottom Sheet

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/system-components/bottom-sheet) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/system-components/bottom-sheet/usage)

Component: Material: BottomSheetScaffold, ModalButtomSheet

## Intro

Bottom sheets are containers with supplementary content that is located at the bottom of the screen.

*Bottom sheet list view (image omitted)* <!-- offline: ../../../media/bottom-sheet-01-8c014fde.png -->

*Bottom sheet list view*

## Usage

**Do**

- Use bottom sheets to show deep-linked content that supplements the screen’s primary UI region.
- Use bottom sheets when representing actions in a list as opposed to menus or simple dialog.
- Use bottom sheets when you need to allow for a wide variety of content and layouts.
- Use bottom sheets when easy access is needed.

**Don't**

- Don’t use bottom sheets for complex information.
- Don’t use bottom sheets to notify a user to take action.

## Anatomy

### Modal Bottom Sheet – List View

Modal bottom sheets are alternatives to inline menus or simple dialogs on mobile, providing room for additional items, longer descriptions, and iconography. They must be dismissed to interact with the underlying content.

*Bottom sheet list view anatomy (image omitted)* <!-- offline: ../../../media/bottom-sheet-02-a2cefcbd.png -->

*Bottom sheet list view anatomy*

**A. Header**

**B. List of Actions**

**C. Divider Line**

*Animation · User interaction with bottom sheet list view (image omitted)* <!-- offline: ../../../media/bottom-sheet-03-b46ac7c9.gif -->

*User interaction with bottom sheet list view*

*Modal bottom sheet list view on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../../media/bottom-sheet-04-bb37f4eb.png -->

*Modal bottom sheet list view on mobile (left) and tablet (right)*

## Behavior and Interaction

Modal bottom sheets present a set of choices while blocking interaction with the rest of the screen. The modal bottom sheets have a default elevation of 16dp, which helps users focus on their available choices.

## Adaptive Design

Modal bottom sheets are primarily used on mobile. However, there is also a bottom sheet solution on tablet.

## Resources

Development: [ButtomSheetScaffold](https://developer.android.com/reference/kotlin/androidx/compose/material3/package-summary#BottomSheetScaffold%28kotlin.Function1,%20androidx.compose.ui.Modifier,%20androidx.compose.material3.BottomSheetScaffoldState,%20androidx.compose.ui.unit.Dp,%20androidx.compose.ui.graphics.Shape,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.unit.Dp,%20androidx.compose.ui.unit.Dp,%20kotlin.Function0,%20kotlin.Boolean,%20kotlin.Function0,%20kotlin.Function1,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.graphics.Color,%20kotlin.Function1%29), [ModalButtomSheet](https://developer.android.com/reference/kotlin/androidx/compose/material3/package-summary#ModalBottomSheet%28kotlin.Function0,%20androidx.compose.ui.Modifier,%20androidx.compose.material3.SheetState,%20androidx.compose.ui.graphics.Shape,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.graphics.Color,%20androidx.compose.ui.unit.Dp,%20androidx.compose.ui.graphics.Color,%20kotlin.Function0,%20kotlin.Function1%29), [ModalButtomSheet](https://github.com/material-components/material-components-android/blob/master/docs/components/BottomSheet.md)

Material Design: [Bottom Sheet](https://material.io/components/sheets-bottom)
