# FAB

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/buttons/fab) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/buttons/fab/usage)

Component: FloatingActionButton

## Intro

The floating action button or FAB is a button variant that displays the most prominent action on screen. It is typically placed on the bottom corner of the screen, but it can also be placed in the center and remains persistent as users scroll through content.

*FAB in compact (left) and expanded (right) size classes (image omitted)* <!-- offline: ../../../media/fab-01-26e36d80.png -->

*FAB on compact (left) and expanded screen (right)*

## Usage

**Do**

Use a FAB for the most important action on screen.

**Don't**

Don’t use a FAB for obscure or unclear actions.

**Top tips**

- Place the FAB on an easily accessible part of the screen.
- Ensure that the FAB action is clear and concise.
- Avoid using multiple FABs to display competing actions on screen.

## Anatomy

### FAB & Extended FAB

**A. Icon**

The icon is a visual glyph that is the main form of communicating the FAB’s action.

**B. Container**

The container is a rectangular shape that encloses the icon and optional label.

**C. Label (Optional)**

The label is used to supplement the icon in instances where additional context is needed in communicating the meaning of the FAB. The label is only used for the extended FAB variant.

*Anatomy of FAB (image omitted)* <!-- offline: ../../../media/fab-02-bda4e34a.png -->

*Anatomy of FAB*

## Behavior and Interaction

### Tapping Interactions

#### Transform

When tapped, the FAB transforms into the intended action to draw a direct connection from the FAB to the container. A new screen is opened.

*FAB transforms into a menu (image omitted)* <!-- offline: ../../../media/fab-03-cb0315cc.png -->

*FAB transforms into a menu*

#### Nested Actions

If supporting actions are needed, multiple small FABs can appear when the user taps on the FAB. To hide the supporting actions, the user taps on the parent FAB.

*Small FABs appear when FAB is pressed (image omitted)* <!-- offline: ../../../media/fab-04-72c77b70.png -->

*Small FABs appear when FAB is pressed*

### Scrolling Behaviors

#### Fixed Behavior

When scrolling, the most common FAB behavior is to remain fixed at the bottom of the screen. This provides a persistent accessible entry point for the user to perform an action.

*FAB remains fixed when scrolling (image omitted)* <!-- offline: ../../../media/fab-05-20ae5ea3.png -->

*FAB remains fixed when scrolling*

#### Disappear & Reappear

Additional behaviors include appear and disappear during a scroll state. For example, the FAB appears while scrolling and disappears after the user stops scrolling, allowing for more screen real estate.

*FAB disappears when scrolling up and reappears when scrolling down (image omitted)* <!-- offline: ../../../media/fab-06-e320cc95.png -->

*FAB disappears when scrolling up and reappears when scrolling down*

#### Collapse & Expand

Extended FABs can collapse while scrolling and expand while the user stops scrolling.

*Extended FAB collapses while scrolling (image omitted)* <!-- offline: ../../../media/fab-07-4cbdddc5.png -->

*Extended FAB collapses while scrolling*

## Adaptive Design

Given the difference in size and screen orientation during usage, the placement of the FAB differs between compact and expanded screen sizes.

### Compact & Expanded Screen Sizes

On compact screen sizes, FABs are placed on the lower right-hand side of the screen, while FABs on expanded screens are placed on the upper left-hand side. These screen-specific placements allow for optimal reachability to the user.

*On compact screens, FAB is placed on the lower right part of the screen (image omitted)* <!-- offline: ../../../media/fab-08-c5a6679d.png -->

*On compact screens, FAB is placed on the lower right part of the screen*

*On expanded screens, FAB is placed on the upper left part of the screen (image omitted)* <!-- offline: ../../../media/fab-09-f31083c8.png -->

*On expanded screens, FAB is placed on the upper left part of the screen*

## Variations

### Size Variations

The FAB has several size variants starting with the baseline FAB variant. The additional size variations provide more flexibility for app teams to fulfill their product needs.

**A. Small FAB**

The small FAB is used in instances where multiple supporting actions of equal importance are needed. It may also be used where screen real estate is limited.

**B. FAB**

FAB is the standard size variant for FABs. It satisfies most use cases, but you may opt for other options based on specific user needs.

**C. Extended FAB**

The extended FAB contains an icon and a text label. The extended FAB can collapse into an FAB in instances where the user scrolls.

**D. Large FAB**

If additional size requirements are needed, use a large FAB to provide a larger touch target.

*Small FAB (A), FAB (B), extended FAB (C), and large FAB (D) (image omitted)* <!-- offline: ../../../media/fab-10-583089fa.png -->

*Small FAB (A), FAB (B), extended FAB (C), and large FAB (D)*

### FAB Styles

The FAB has two style variants, primary and secondary styles. Use these styles based on the visual hierarchy according to their visual hierarchy.

**A. Primary Style**

The primary style is the most visually prominent style on screen. Use this style variant as the single action on screen.

**B. Secondary Style**

The secondary style is the subdued variant of the primary style. Use this style in stances where a prominent action is needed without the visual prominence of a primary button.

*Primary style (A) and secondary style (B) (image omitted)* <!-- offline: ../../../media/fab-11-7e822111.png -->

*Primary style (A) and secondary style (B)*

## Resources

Development: [Button](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/button.html#button)

Material Design: [FAB](https://m3.material.io/components/floating-action-button/overview)

Related Components/Patterns: [Button](button.md), [Navigation Rail](../m3-standard-components/navigation-rail.md)
