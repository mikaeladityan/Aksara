# Iconography

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/foundations/iconography)

## Intro

SAP icons have been redesigned for the Horizon visual theme with a fresh, friendly, and bold style. The new icons maintain consistency of size, stroke, and visual balance and are tailored for simple and direct user interaction, using metaphors that are easy to understand in an enterprise setting.

*SAP icon library (image omitted)* <!-- offline: ../../media/iconography-01-147ce3ee.png -->

*SAP icon library*

## Usage

**Do**

- Use the SAP icon library.
- Use icons to highlight important actions for users.
- Use icons to indicate navigation actions to other screens.
- Use icons that are clear to the user

**Don't**

- Don’t use different-sized icons.
- Don’t use third-party icons.
- Don’t use icons that are ambiguous.

## Design Language

The SAP icon library communicates the following SAP Design principles:

- Simple
- Fresh
- Neutral
- Modern

## Icon Grid

The standard size of SAP Icons is based on a 24dp grid. This grid size is used to design SAP icon used within our components and is based on the [increment system](adaptive-layout/layout.md). The 24dp area serves as a container where the actual icon graphic sits.

*24 x 24 grid (1X scale) (image omitted)* <!-- offline: ../../media/iconography-02-a8622f6b.png -->

*24 x 24 grid (1X scale)*

*24 x 24 grid (10X scale) (image omitted)* <!-- offline: ../../media/iconography-03-c31488e2.png -->

*24 x 24 grid (10X scale)*

## Live Area

SAP icons are designed within a 20dp x 20dp live area. This means that the icon has top and bottom paddings within the icon itself and ensures a sense of break between icon and any other UI elements.

*Live area, designated space for your icon (image omitted)* <!-- offline: ../../media/iconography-04-60dabf86.png -->

*Live area, designated space for your icon*

*Padding space, to provide ample space around your icon (image omitted)* <!-- offline: ../../media/iconography-05-b018241a.png -->

*Padding space, to provide ample space around your icon*

## Pixel Alignment

When designing custom icons, ensure that icons use full pixels. This means they should have whole number units, with no decimals to maintain clarity on screens with high pixel density.

**Do**

*Aligned icon showing crisp edges (image omitted)* <!-- offline: ../../media/iconography-06-f97ac43a.png -->

*Aligned icon showing crisp edges*

Use full pixel units when designing custom icons. This means pixels should have whole number units, with no decimals to maintain clarity on screens with high pixel density.

**Don't**

*Misaligned icon showing blurred edges (image omitted)* <!-- offline: ../../media/iconography-07-8aaed5bf.png -->

*Misaligned icon showing blurred edges*

Don’t design custom icons where pixel units fall in between pixels, these are called half pixels. Half-pixeled units will look blurry on screens with high pixel density.

## Resources

SAP Icons: [SAP UI5 Icon Explorer](https://sapui5.hana.ondemand.com/sdk/test-resources/sap/m/demokit/iconExplorer/webapp/index.html#/overview/SAP-icons)

SAP Icons: SAP UI5 SVG Vector Icons

Layout: [Increment System](adaptive-layout/layout.md)

SAP Fiori for iOS: [Iconography](https://www.sap.com/design-system/fiori-design-ios/foundations/iconography)
