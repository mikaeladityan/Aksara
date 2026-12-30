# Overview

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/m3-standard-components/overview)

## Intro

As SAP Fiori for Android transitions to the Horizon theme with its tonal option, updates for specific Material 3 components have been discontinued, shifting our focus to only providing support for the Horizon theme.

## Themeable Elements

M3 standard components must be customized to match SAP Fiori for Android’s fundamental style that defines the design language, including Horizon’s:

- [Tonal option](../../foundations/colors/horizon-theme.md)
- [Typography](../../foundations/typography.md)
- [Iconography](../../foundations/iconography.md)

## Available Components

While our design guidelines offer additional insights, we recommend referring to [Google's Material Design guidelines](https://m3.material.io/) for comprehensive information.

- [App Bar](top-app-bar.md)
- [Navigation Bar](navigation-bar.md)
- [Navigation Rail](navigation-rail.md)
- [Search](search.md)
- [Tabs](tabs.md)

## Accessibility

All states of the M3 standard components need to be tested to ensure that the default states meet [SAP accessibility standards.](../../foundations/accessibility.md)

### Focus Visible

In focus state, M3 standard components don’t feature an outline indicator. The outline indicator surrounds the container and matches its shape. For example, in instances where the container is oval, the focus indicator also gets an oval shape.

See [Accessibility](../../foundations/accessibility.md#focus-indicator) for more information.

**Container**

Outline: Color Primary, stroke 2dp
Fill: On Surface Opacity 10%

*Focus Visible 1 (image omitted)* <!-- offline: ../../../media/overview-01-12807ef1.png -->

*Focus shapes: square without and with rounded corners and circle*

*Focus Visible 2 (image omitted)* <!-- offline: ../../../media/overview-02-ad33dd97.png -->

*Focus state examples: navigation bar item (top) and app bar item (bottom)*
