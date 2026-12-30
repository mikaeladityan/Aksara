# Page Header

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/headers/page-header) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/headers/page-header/usage)

Component: FioriObjectHeader

## Intro

The page header is the topmost section of a page that provides key information about the current object or user, along with primary actions. It unifies the object header and profile header into a single, flexible component that adapts to different contexts and layouts. Designed with a slot-based structure, it allows for customized content and arrangement while maintaining visual consistency across apps.

*Object header with two pages on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../../media/page-header-01-ed7f267e.png -->

*Page header on compact screen (left) and expanded screen (right)*

## Usage

**Do**

Use concise wording.

**Don't**

Don’t use wordy or lengthy content in the page header.

## Anatomy

**A. Main Content Area**

The main content area contains information about the object, such as image, title, status, and supporting attributes. Additional information such as description and header chart may be placed on other pages based on space.

**B. Pagination (Optional)**

Pagination is a non-interactive visual indicator consisting of inline dots indicating the number of pages on the object header and the user’s position on the page.

It is used as an overflow if the object header must support multiple content types such as description, charts, or KPI.

*Anatomy of the object header (image omitted)* <!-- offline: ../../../media/page-header-02-a7603ce4.png -->

*Page header anatomy*

## Behavior and Interaction

### Scroll Collapse

The header moves along as users scroll down the page as default setting. Content scrolls down under the app bar.

If the user scrolls up, the header collapses to show more vertical areas. If the user scrolls back, the header returns to its default height.

*Animation · Scroll collapse (image omitted)* <!-- offline: ../../../media/page-header-03-dd9ddcda.gif -->

*Scroll collapse*

### Horizontal Swipe

To fit different content types, content can be distributed into a collection of slides. To navigate, the user horizontally swipes to move between slides. A pagination indicator is displayed at the bottom of the page header to indicate the total number of slides and the user’s current position in the collection of slides.

*Animation · Horizontal swipe (image omitted)* <!-- offline: ../../../media/page-header-04-77801608.gif -->

*Horizontal swipe*

### Action Button

The header itself is not clickable. Only the action buttons placed in the header are interactive.

*Animation · Horizontal swipe (image omitted)* <!-- offline: ../../../media/page-header-05-65fe7369.gif -->

*Selecting the overflow icon button in the header*

### Push Navigation

Tappable header chart titles can be enabled to allow the user to push navigate from the page header to the full-screen chart and vice versa. Tappable header chart titles are tinted in CTA colors to indicate their interactivity.

*Animation · Push navigation (image omitted)* <!-- offline: ../../../media/page-header-06-94bf4625.gif -->

*Push navigation*

## Variations

### Object Header

The object header is the topmost area in the object’s detail page that provides a detailed glimpse of that object. The object header provides an area that contains information such as object title, subtitle, and description amongst other supplementary information.

*Variations of the object header on mobile and tablet (image omitted)* <!-- offline: ../../../media/page-header-07-00ea4c15.png -->

*Object header on compact screen*

### Profile Header

The profile header gives a quick intro to the user. It also includes methods to contact that person quickly without needing to access a different area of the profile page.

*Variations of the object header on mobile and tablet (image omitted)* <!-- offline: ../../../media/page-header-08-18b33361.png -->

*Profile header on compact screen*

## Adaptive Design

For compact screen sizes, page headers are designed to be narrower, optimizing the limited screen width of phones for a better portrait view.

In contrast, medium and expanded sizes allow for wider page headers, making better use of the available space and creating a more open and attractive layout.

*Adaptive Design 9 (image omitted)* <!-- offline: ../../../media/page-header-09-e4b77b07.png -->

*Page header in compact screen (left) and expended screen (right)*

The page header also allows for multiple alignment options.

*Adaptive Design 10 (image omitted)* <!-- offline: ../../../media/page-header-10-2f8e2d62.png -->

*Profile header centered-aligned in compact screen (left) and left-aligned in expended screen (right)*

On expanded screens, longer content can adapt to various layout structures. When transitioning to a compact screen, it can be spread across multiple slides, utilizing pagination to indicate horizontal swiping.

*Adaptive Design 11 (image omitted)* <!-- offline: ../../../media/page-header-11-9393eed6.png -->

*Extra content and fit in expanded screen(left) and move the extra content to the second page in compact screen (right)*

## Best Practices

The page header component can be tailored for different scenarios by taking advantage of its flexible layout and alignment options.

*Best Practices 12 (image omitted)* <!-- offline: ../../../media/page-header-12-eab862ad.png -->

*Best practices for the page header*

## Resources

Development: [FioriPageHeader](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/page-header.html), [FioriObjectHeader](../../../sdk/object-header.md), [ObjectHeader](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/object-header.html)

SAP Fiori iOS: [Object Header](https://www.sap.com/design-system/fiori-design-ios/ui-elements/header), [Profile Header](https://www.sap.com/design-system/fiori-design-ios/components/headers/profile-header)
