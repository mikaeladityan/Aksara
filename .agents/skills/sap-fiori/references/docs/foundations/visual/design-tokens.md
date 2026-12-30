# Design Tokens

## Intro

SAP offers design tokens for color, typography, shadow, and metrics in a central repository. The central design token styles can be used in Figma and are linked directly to the SAP base theming content implementation that is used for all products to adopt the SAP standard and accessibility themes across all SAP technologies and platforms. Using design tokens instead of hard-coded values can streamline the work of building, maintaining, and scaling products with a design system.

## What Are Design Tokens?

Tokens help maintain alignment and consistency in a design system and replace hard-coded values, such as hex codes for style values, with self-explanatory names that are easy to map to UI components. Tokens work across SAP technologies and are mapped 1:1 with theming variables provided in multiple formats in the SAP theming base content.

### Token Hierarchy

There are three kinds of token:

1\. **Internal reference tokens**

Reference tokens contain primary and secondary colors that make up the essence of the theme and can be very different in each theme. These tokens are not intended for use in the control implementation.

**Guideline:**

**Do not use reference tokens in the CSS of UI controls.** Reference tokens are used within component mapping but may change from theme to theme.

2\. **Main/base tokens**

These are high-level tokens, such as sapBrandColor, sapBaseColor, sapHighlightColor, and sapTextColor. They provide a base token that can connect to several component tokens. This also allows quick themeability of SAP applications.

3\. **Component tokens**

Component tokens are semantically named tokens that represent all of the component parts at an atomic level. Component tokens enable detailed themeability of SAP UI components, and are the styles documented in design specifications. Component tokens use names that remain stable from theme to theme. They are aligned 1:1 with the CSS variables provided for all SAP UI technologies.

*Image: Relationship between reference tokens, main/base tokens, and component tokens*

### Why are design tokens important?

Tokens serve as a single source of truth for recording design decisions and modifications for each supported theme in the SAP design system. With tokens, style changes are spread consistently throughout the entire SAP framework of technologies. Because tokens are meaningful and reusable, they allow for standardized updates to themes and other requirements, such as implementing a high-contrast color scheme for better visibility. Design tokens also help keep track of changes as the design system evolves, ensuring consistent experiences over time.

### SAP component tokens consist of 3 parts:

- **Token name**: An understandable semantic name that is connected to a UI component. For example, sapButton\_Background or\
  sapButton\_BorderCornerRadius
- **Token value**: An associated value, such as a color value (like HEX or HLSA), metrics (like 0.5rem / 8px), or even a combination of values. The value of a token can refer to any CSS-compatible property value.\
  Component tokens are usually mapped to main tokens or can map to other component tokens. The mapping of tokens is based on the logic of the theming concept and also helps to ensure that style values can be reused within several components.
- **Token type**: Specifies the type of value associated with a design token. This information allows any tool that supports the standard structure to interpret those values reliably. Examples of token types are: color, font-size, font-family, dimension, corner-radius, border-style.

*Image: One stable set of design tokens with different values per theme*

Design tokens meaningfully connect style choices that would otherwise lack a clear relationship.\
For example, if a designer’s mock-up and a developer’s implementation both reference the same component token called sapButton\_Emphasized\_Background, then design and development can be confident that the same color will be used in both places. This consistency remains in place even when the color value assigned to a token gets updated.

*Image: Design tokens are named the same as theming variables.*

## Cross-Technology Design Tokens

SAP has invested in applying theming variables to all of the UI components over the years and this has paid off. The names of the design tokens match 1:1 with the names of the theme variables that are implemented within SAP’s central theming base content repository. With design tokens, you can now download, customize, and apply SAP styles and integrate them across your design and development process.

Tokens and theming variables allow design decisions to be documented in a cross-technology and shareable format.

*Image: The SAP theming base content repository provides all of the foundational theme assets for all of the main SAP UI technology frameworks.*

## How To Read Tokens

Although some components may have deviating names, the rules below describe the **common naming conventions for SAP**.

| **1** | All token names in a design system start with our company name in lower case, such as<br>**sap**<br>Button_Background.<br>The direct component name or semantic usage is then connected to the sap name.<br>Examples of main/base parameters: sap **BrandColor**, sap **BaseColor**, sap **TextColor**<br>Examples of component names: sap **Button**, sap **List** |
|---|---|
| **2** | For components, additional styles or semantics are separated by underscores.<br>Example: sapButton **_Emphasized**_Hover_Background |
| **3** | Component states or additional identifiers should ideally be placed after the component name and before the direct usage name.<br>Example: sapButton_Emphasized_**Hover**_Background |
| **4** | The token name ends with a name that should directly describe exactly what the token is used for. The usage is separated with an underscore.<br>Examples: sapButton **_Background**, sapField_**BorderColor** |

*Image: How to read SAP design token naming*

## Tokens and Style Variable Libraries

Design tokens are the basis for the Horizon-themed style libraries that are available as Figma assets. **The Horizon styles and variables are included in UI kits provided by SAP design teams. They are created to enable teams to connect styles that come directly from the SAP technology implementations.**

SAP customers or partners who wish to preview the themes, or even simulate the creation of custom themes directly in the Figma design tool, have the following options:

**Using Figma Variables**

- ⁠UI kits produced by SAP design teams inherit centrally created Figma variables.
- You can preview the light and dark themes by switching modes using Figma variables.

**Simulating Custom Theming**

- To view variable collections within SAP product UI kits, you can set SAP-created Figma variables locally with the use of a 3rd-party plugin.
- Design tokens can be pulled from the base theming content repository provided by SAP.
- You can simulate custom theme creation using a 3rd-party token plugin. These token connections simulate the style mapping connections used in SAP theming tools, like the UI theme designer provided by SAP.
- Token plugins allow the creation of custom Figma variable modes (simulating custom theme creation). It is then possible to easily switch between the standard and custom themes within Figma.

*Image: Variables created by SAP*

## Related Links

#### Related Guidelines

[Theming](theming.md)\
An explanation of the theming concept.

[Morning Horizon Colors](colors/morning-horizon.md)\
An overview of the Morning Horizon theme colors.

[Evening Horizon Colors](colors/evening-horizon.md)\
An overview of the Evening Horizon theme colors.

SAP S/4HANA UI Kit\
Morning \& Evening Figma style libraries as part of the Figma download assets.
