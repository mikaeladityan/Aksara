# Profile & Settings

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/profile-and-settings) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/profile-and-settings/usage)

## Intro

The Profile & Settings pattern provides a centralized entry point for account management and app specific preferences. It follows a list-detail navigation model and is accessed from the avatar in the home screen of the app bar.

*Intro 1 (image omitted)* <!-- offline: ../../media/profile-and-settings-01-ca860a1c.png -->

*Profile and settings in a list-detail layout in compact (left) and large window size (right)*

## Anatomy

### List-Page and Detail Page

**A. Top App Bar**

The profile header can include a profile image, name, job title, and user actions such as changing the profile image or managing work shifts. If no image is available, initials can be used.

**B. Search Bar (Optional)**

The search bar helps users quickly find specific settings. It is optional but recommended if there are many settings to navigate through.

**C. Profile Section**

The profile section includes all profile-related settings. It consists of a profile header component and may contain an object cell for additional profile actions, such as “Change employment.”

The profile section scrolls with the parent.

**D. Section Body – List Page**

The section body presents individual grouped settings. For apps with fewer than 15 settings options, use section bodies to organize content as on the detail page.

When grouping settings, separate individual sections with a consistent 16dp vertical spacing.

**E. “Sign Out” Button**

The “Sign Out” button enables users to log out of the application. It consists of a single button component placed under the section body and aligned to the right.

*List-Page and Detail Page 2 (image omitted)* <!-- offline: ../../media/profile-and-settings-02-d3a723a5.png -->

“Profile & Settings” list page anatomy

**F. Section Body – Detail Page**

On the detail page, the section body is divided into logically grouped sections. Each section can include various component types, such as list picker form cells or switch form cells, depending on the setting’s required interaction.

If an **external link** is added that redirects the user to another application or website, use the **“sap-icon-link-external icon”** in the cell to indicate this.

*List-Page and Detail Page 3 (image omitted)* <!-- offline: ../../media/profile-and-settings-03-7aeafc09.png -->

“Profile & Settings” detail page anatomy

### Sections

**A. Section Header**

The section header component sits directly above category cells and displays the category name for group identification.

**B. First Cell**

The first cell in the list uses 16dp rounded top corners and 4dp at the bottom, emphasizing its position at the top of the section.

**C. Intermediate Cells**

Each intermediate cell features 4dp rounded corners and is separated from other cells by a 2dp vertical spacing, ensuring consistent grouping and spacing.

**D. Last Cell**

The last cell has 4dp rounding at the top and 16dp at the bottom, visually marking the end of the section.

*Sections 4 (image omitted)* <!-- offline: ../../media/profile-and-settings-04-7bbd840e.png -->

“Profile & Settings” section anatomy

**Information**

There should always be a section for general settings and information, such as the system version, one or more sections for app-specific functionalities, and a section for support-related settings, including legal and privacy settings, FAQ, and help. This setup helps users quickly find important settings and keeps the settings organized and accessible.

## Behavior and Interaction

### Navigating to the “Profile & Settings” Screen

To maintain consistency across all SAP products, the entry point for the “Profile & Settings” screen is located on the right side in the top app bar. It’s recommended to place the user profile on the home screen only.

*Navigating to the “Profile & Settings” Screen 5 (image omitted)* <!-- offline: ../../media/profile-and-settings-05-e9ec8487.png -->

*“Profile & Settings” placement in compact and expanded window size classes*

When users open the “Profile & Settings” page, a list page is displayed. If there are fewer than 15 settings, all options remain directly accessible on the list. For more than 15 settings, the list page shows grouped sections that can be drilled down, with individual settings appearing in a detail page or pane within the adaptive layout.

#### Drilldown to Detail Page

When a category is selected, a detail page opens, listing the settings within that category. On this detail page, settings are organized into groups and sorted by relevance.

*Animation · Drilldown to Detail Page 6 (image omitted)* <!-- offline: ../../media/profile-and-settings-06-26b0787b.gif -->

*Drilling down to a detail page*

#### Modal Screen for Profile Action

For certain profile actions, a modal dialog is triggered, allowing users to select or update specific attributes, such as employment status. This interaction pattern is versatile and can be applied to a range of profile-related choices, providing a focused, distraction-free environment for making individual selections or confirmations.

*Animation · Modal Screen for Profile Action 7 (image omitted)* <!-- offline: ../../media/profile-and-settings-07-7fa18470.gif -->

*Performing profile actions in a modal screen*

#### Profile Settings

Clicking on the profile header, a drilldown takes users to a detail page with profile settings that can be customized to the use case of the application. On this page, users can review their saved personal data and apply changes if the application’s use case allows it.

*Animation · Profile Settings 8 (image omitted)* <!-- offline: ../../media/profile-and-settings-08-c68d25c3.gif -->

*Drilling down to customized profile settings*

## Adaptive Design

The Profile & Settings pattern adapts to compact, medium, extended, and large devices/ layouts.

A medium vertical layout behaves similarly to compact devices, utilizing a drilldown pattern for navigation.

*Animation · Adaptive Design 9 (image omitted)* <!-- offline: ../../media/profile-and-settings-09-bfa28997.gif -->

*“Profile & Settings” screen in a medium vertical layout*

When the device orientation switches to medium horizontal, the adaptive list-detail pattern is activated, displaying a multi-pane layout with a list pane and a detail pane displayed side-by-side, which enhances usability on wider screens. This breakpoint marks the transition from single-column to multi-column navigation, optimizing the interface based on available horizontal space.

*Animation · Adaptive Design 10 (image omitted)* <!-- offline: ../../media/profile-and-settings-10-adf0b501.gif -->

*“Profile & Settings” screen in a medium horizontal (expanded) layout*

For all larger device classes, the adaptive list-detail pattern is applied. The UI consists of a side-by-side layout with a list pane and a detail pane. When users select a category or setting from the list pane, the corresponding detail page appears in the detail pane.

The selected category is highlighted using a secondary container fill, helping users track their context. This layout leverages the extra space, supporting efficient multi-panel navigation, and improving discoverability of settings.

*Animation · Adaptive Design 11 (image omitted)* <!-- offline: ../../media/profile-and-settings-11-e8f94a29.gif -->

*Profile and settings interaction in a large device class*

**Information**

For large pane sizes, the profile picture, if available, is displayed in the detail pane instead of being in a separate category.

*Slide 1 of 4 (image omitted)* <!-- offline: ../../media/profile-and-settings-12-85b8f718.png -->

*Slide 2 of 4 (image omitted)* <!-- offline: ../../media/profile-and-settings-13-a4a65573.png -->

*Slide 3 of 4 (image omitted)* <!-- offline: ../../media/profile-and-settings-14-ff4c7c26.png -->

*Slide 4 of 4 (image omitted)* <!-- offline: ../../media/profile-and-settings-15-4ea738cd.png -->

## Best Practices

### Iconography

You may choose whether to use iconography. Icons are recommended if your app does not use many icons elsewhere—this helps avoid duplicating icon styles across the interface. When you do use iconography, ensure that the icons are visually relevant to the action or setting. For grouped sections, always use consistent icon colors within the same group to maintain visual clarity and strengthen category association.

*Iconography 16 (image omitted)* <!-- offline: ../../media/profile-and-settings-16-77c4691d.png -->

### Sections

When using sections to organize the settings, consider doing the following:

- **Group thematically:** Logically organize related settings together, such as placing all privacy options within one section.
- **Keep categories distin**ct: Ensure settings appear in only one group with clear thematic boundaries.
- **Consolidate groups wisely:** If a group has just one setting, evaluate if it requires a separate category.
- **Use headings & dividers:** Apply clear and unique group titles and visual separators to distinguish between groups.
- **Use unique titles:** Use distinctive group titles and avoid generic labels like “Setting” on individual items.
- **Maintain clarity:** When there are over 15 settings, use sublists or subpages for better navigation.
- **Use consistent layouts:** Ensure uniform spacing, colors, and icons within each category for a cohesive look and feel.
- **Keep groups concise:** Aim for group sizes between three and seven items, minimizing cognitive load.
- **Prioritize important groups:** Place the most relevant or frequently used sections at the top.

## Resources

SAP Fiori for iOS: [Profile and Settings](https://www.sap.com/design-system/fiori-design-ios/page-types/profile-settings)

Related Components/ Pattern: [Canonical Layout](../foundations/adaptive-layout/canonical-layouts.md), [List-Detail Overview](../layouts/list-detail/list-detail-overview.md)
