# KPI Header

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/headers/kpi-header) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/headers/kpi-header/usage)

Component: Fiori: KpiView

## Intro

The KPI header displays a quick summary of KPI data to the user. It is typically used in an overview pattern to provide the user with contextual information at a glance

*KPI header on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../../media/kpi-header-01-eb8f2a5f.png -->

*KPI header on mobile (left) and tablet (right)*

## Anatomy

The KPI header is a container that includes multiple KPIs that are important to the user. KPIs in the KPI header are laid out horizontally with fixed padding. To maintain legibility, a limited number of KPIs may be displayed side-by-side in the KPI header depending on the device’s maximum width.

**A. App Bar**

The app bar content varies depending on the architecture, but the KPI header must always have an app bar to allow users to navigate and identify the title of the screen.

**B. KPI**

The KPI metric is always the most prominent element of the KPI header component.

**C. Pagination**

If the content must use two or more slides, pagination is represented using dots to indicate the number of slides and is being displayed. The pagination dots are non-interactive and solely act as indicators.

*KPI anatomy (image omitted)* <!-- offline: ../../../media/kpi-header-02-4a2c6cf6.png -->

*KPI anatomy*

*KPI progress view anatomy (image omitted)* <!-- offline: ../../../media/kpi-header-03-72726af6.png -->

*KPI progress view anatomy*

## Adaptive Design

### Compact Screen

On compact screens, only up to two standard KPIs may appear in one slide together as long as they do not exceed the maximum width for the header area of the device. There may only be one KPI progress view per slide.

*KPIs on mobile (image omitted)* <!-- offline: ../../../media/kpi-header-04-7d876867.png -->

*KPIs on compact screen*

### Expanded Screen

On expanded screens, only up to three standard KPIs or KPI progress views may appear in one slide together as long as they do not exceed the maximum width for the header area of the device.

*KPIs on tablet (image omitted)* <!-- offline: ../../../media/kpi-header-05-4e558174.png -->

*KPIs on expanded screen*

## Resources

Development: [KPI Headers](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/kpiheader.html)

SAP Fiori for iOS: [KPI Header](https://www.sap.com/design-system/fiori-design-ios/components/headers/kpi-header)

Related Components/Patterns: [KPIs](../kpis.md)
