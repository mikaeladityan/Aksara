# Design Tokens

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/foundations/design-tokens)

## Intro

Design tokens are our cross-platform solution to managing color across iOS and Android. Design tokens are stored pieces of UI information such as color, spacing, sizing, and typography that collectively make up our design system’s visual identity. Additionally, design tokens help us to maintain visual consistency, scale design decisions, and are simple to maintain and update.

*Token groups (left) with Token types (right) (image omitted)* <!-- offline: ../../media/design-tokens-01-5fa3b8ce.png -->

*Token groups (left) with Token types (right)*

## Token Hierarchy

The token hierarchy adds structure and scalability to visual assets in a design system. Each level of the design token hierarchy adds a layer of abstraction that informs designers and developers on how a design token should be used.

*Token hierarchy shows the different levels of design tokens (image omitted)* <!-- offline: ../../media/design-tokens-02-3b364451.png -->

*Token hierarchy shows the different levels of design tokens*

#### Reference Tokens

Reference tokens are the foundational elements of a company’s theme by storing the static values of a design decision such as hex code, line height, and typography values. Since the reference token naming does not indicate its usage, they should not be used directly in components and UI elements.

*The reference token is used as a foundation for other tokens. (image omitted)* <!-- offline: ../../media/design-tokens-03-a93607d4.png -->

*The reference token is used as a foundation for other tokens.*

#### Semantic Tokens

Semantic tokens define the specific role by which a referenced token should be used within the UI. This scales the design language throughout a specific theme or context allowing for themeability across the SAP BTP SDK for Android and iOS. Additionally, semantic tokens assign light and dark mode definitions for each semantic definition providing alignment between modes.

*The semantic token is used directly within the UI. (image omitted)* <!-- offline: ../../media/design-tokens-04-8de53d05.png -->

*The semantic token is used directly within the UI.*

## Token Naming

This token naming is platform-agnostic and follows a set structure logic that can be used across mobile platforms.

*The naming structure of a design token shows the naming logic (image omitted)* <!-- offline: ../../media/design-tokens-05-726ed547.png -->

*The naming structure of a design token shows the naming logic*

#### 1. Company Name

Company name indicates which company’s design system the token belongs to. In our instance we use “sap” to indicate SAP design token system.

#### 2. Level

Level indicates which level in the token hierarchy the token belongs to. There are two levels in our token hierarchy, reference tokens and semantic tokens.

#### 3. Category

Category indicates the type of token. There are five categories in our token system such as color, spacing, sizing, corner radius, and typography.

#### 4. Group

Group refers only to color tokens and indicates which grouping the token belongs to. There are five groupings in the color token system such as brand, neutral, status, accents, and header.

#### 5. Usage

Usage refers only to color tokens and indicates where in the UI the token should be used. There are three sub-groupings in the color token system that explicitly inform developers and designers on the tokens usage such as background, foreground, and stroke.

#### 6. Scale

Scale indicates the token’s sequence within a category, group, or subgroup. A scale’s number sequence is dependent on the type of token, token group, or subgroup.

## Theme

Theme refers to the Horizon reference color palette however this baseline theme can be swapped out to a company’s own. For example, Horizon is the baseline theme for our SDK which includes reference colors Blue, Grey, Mango, Indigo, etc. Swapping our baseline theme would cascade a company’s brand colors down to every aspect of the UI allowing for theming. Design tokens only facilitate this scalability of our design system.

## Light and Dark Mode

Each semantic color token definition stores values for both Morning Horizon (light mode) and Evening Horizon (dark mode). Since multiple modes are built-into each color token definition, this helps designers and developers apply color tokens to each UI element consistently across modes.

1. Morning (Light)
2. Evening (Dark)

*The semantic token stores the value for both light and dark mode (image omitted)* <!-- offline: ../../media/design-tokens-06-445265ea.png -->

*The semantic token stores the value for both light and dark mode*

## Native OS Mapping

Design tokens map to the native OS APIs. This allows us to implement design tokens across both iOS and Android while preserving the native OS components, behaviors, and interactions. Having a unified workflow would improve the management of all visual assets and better alignment between iOS and Android platforms. Stakeholders would also benefit by making it easier to consume the SDK and our UI Kits.

1. Semantic Token (Horizon)
2. System Token (Material 3)
3. Component Token (Material 3)

*The semantic token stores the value for both light and dark mode. (image omitted)* <!-- offline: ../../media/design-tokens-07-8aeb1c03.png -->

*The semantic token stores the value for both light and dark mode.*

## Resources

SAP Fiori for iOS: [Design Tokens](https://www.sap.com/design-system/fiori-design-ios/foundations/design-tokens)

SAP Fiori for Web: [Design Tokens](https://www.sap.com/design-system/fiori-design-web/foundations/visual/design-tokens)

Material Design: [Design Tokens](https://m3.material.io/foundations/design-tokens/overview)

Related Components/Patterns: [Colors](colors/colors.md), [Theming](theming.md)
