# SAP Fiori Visual Foundations (v1.154)

Themes, color, type, icons, density, elevation, tokens, illustrations, motion and chart colors, expressed as stack-neutral values plus the official SAP token names.

## Contents

- Themes
- Color
- Typography
- Iconography
- Spacing, layout width and density
- Shadows and corner radii
- Design tokens and theming
- UX illustrations
- Motion
- Chart color palettes

## Themes

| Theme | Mode | Status | WCAG target |
|---|---|---|---|
| Morning Horizon | Light | **Latest / default** SAP theme | 2.2 AA |
| Evening Horizon | Dark | Optional dark theme of Horizon | 2.2 AA |
| Horizon High-Contrast Black / White (HCB / HCW) | Accessibility | Dedicated high-contrast themes | 2.2 AAA |
| Quartz Light / Quartz Dark | Light / Dark | Alternative themes | 2.1 AA |
| Quartz HCB / HCW | Accessibility | Alternative | 2.1 AAA |
| Belize / Belize Plus (+ HCB / HCW) | Light | Older theme; not listed among current alternatives on the Theming page | 2.0 AA (HC: AAA) |

- Start new apps on Morning Horizon; offer Evening Horizon as user preference (night work, factories, low-light, outdoor at night).
- A dark theme does **not** replace high-contrast themes. Offer HCB/HCW for users who need AAA.
- Pick the theme family that matches the WCAG policy your organization must meet.

Source: [Theming](docs/foundations/visual/theming.md), [Visual Design Foundations](docs/foundations/visual/look-feel-and-wording.md), [Evening Horizon](docs/foundations/visual/colors/evening-horizon.md), [Quartz Dark](docs/foundations/visual/colors/quartz-dark-colors.md)

## Color

### Structure

- **DNA reference palette**: 9 hues x 11 shades, plus pure white and black. Base of every theme. Never use directly in component CSS.
- **UI theme reference colors** per theme, grouped as: **Primary** (main UI colors), **Secondary/Accent**, **Grayscale**, **Semantic** (value states), plus **Indication** colors.
- Reference values map to stable, semantically named **control parameters** (component tokens). Style components with those, not with reference hex values.
- Balance: calm, reduced backgrounds; vibrant foreground colors carry importance.

DNA contrast rules (shade numbers 1–11):

| Element type | Rule |
|---|---|
| Decorative | Shade 7 on shade 1, or shade 6 on white |
| Essential | Shade 8 on shade 1 or 2, or shade 7 on white |
| High contrast | Shade 9 on shade 1, or shade 9 on white |

### Horizon reference values

| Role | Morning Horizon | Evening Horizon |
|---|---|---|
| Primary 1 – List selection | `#EBF8FF` | `#1D2D3E` |
| Primary 2 – Brand / highlight | `#0070F2` | `#4DB1FF` |
| Primary 3 – Base color, app headers, containers, cards | `#FFFFFF` | `#1D232A` |
| Primary 4 – Home / app content background | `#F5F6F7` | `#12171C` |
| Primary 5 – Borders and derived controls | `#758CA4` | `#A9B4BE` (grayscale table lists `#758CA4`) |
| Primary 6 – Text and titles | `#131E29` | `#F5F6F7` |
| Primary 7 – Subtitles, labels, placeholder | `#556B82` | `#8396A8` |
| Header / container borders | `#D9D9D9` | `#2E3742` |
| List / table borders | `#E5E5E5` | `#2E3742` |
| Table group header background | `#EFF1F2` | `#171B21` |
| **Negative** foreground / background | `#AA0808` / `#FFEAF4` | `#FA6161` / `#490000` |
| **Critical** foreground / background | `#E76500` / `#FFF8D6` | `#FFDF72` / `#382700` |
| **Positive** foreground / background | `#256F3A` / `#F5FAE5` | `#97DD40` / `#143E20` |
| **Neutral** foreground / background | `#788FA6` / `#EFF1F2` | `#A9B4BE` / `#242E38` |
| **Information** foreground / background | `#0070F2` / `#E1F4FF` | `#4DB1FF` / `#00144A` |

**Text vs. element colors (theme tokens).** The "foreground" values above are the theme's
semantic reference colors. For **text**, use the `sap*TextColor` tokens. Some reference colors
are too light for 14px text on white (WCAG 1.4.3 needs 4.5:1). Use `sap*ElementColor` for
icons, borders, and charts (3:1).

| Value state | Text token (Morning / Evening) | Contrast on white (Morning) | Element token (Morning / Evening) |
|---|---|---|---|
| Negative | `sapNegativeTextColor` `#AA0808` / `#FA6161` | 7.64:1 | `sapNegativeElementColor` `#F53232` / `#FA6161` |
| Critical | `sapCriticalTextColor` `#B44F00` / `#FFDF72` | 5.17:1 | `sapCriticalElementColor` `#E76500` / `#F7BF00` |
| Positive | `sapPositiveTextColor` `#256F3A` / `#97DD40` | 6.15:1 | `sapPositiveElementColor` `#30914C` / `#6DAD1F` |
| Information | `sapInformativeTextColor` `#0064D9` / `#4DB1FF` | 5.49:1 | `sapInformativeElementColor` `#0070F2` / `#4DB1FF` |
| Neutral | `sapNeutralTextColor` `#131E29` / `#F5F6F7` | 16.86:1 | `sapNeutralElementColor` `#788FA6` / `#A9B4BE` |

Do not use `#E76500` (3.36:1) or `#788FA6` (3.34:1) for small text on white. Other text
tokens: `sapTextColor` / `sapTitleColor` `#131E29`, labels `sapContent_LabelColor` `#556B82`,
links `sapLinkColor` `#0064D9`, focus `sapContent_FocusColor` `#0032A5` (2px). Field border
`sapField_BorderColor` `#556B81`. Source: SAP Theming Base Content 11.36.5
(`sap_horizon`, `sap_horizon_dark`). The kit's `assets/fiori-horizon.css` carries Morning and
Evening Horizon. High Contrast Black and White live in `assets/fiori-horizon-hc.css`: load it
after `fiori-horizon.css` whenever the app offers a high-contrast theme or follows the OS
(`data-theme="auto"`); see [CSS Kit](css-kit.md).

Accent 1–10 (decorative accents; not for direct control styling):

| Theme | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Morning | `#D27700` | `#AA0808` | `#BA066C` | `#A100C2` | `#5D36FF` | `#0057D2` | `#046C7A` | `#256F3A` | `#6C32A9` | `#5B738B` |
| Evening | `#FFDF72` | `#FF8CB2` | `#FECBDA` | `#FFAFED` | `#D3B6FF` | `#A6E0FF` | `#64EDD2` | `#BDE986` | `#B995E0` | `#D5DADD` |

Indication colors `sapIndicationColor_1`…`_10`:

| Theme | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Morning | `#840606` | `#AA0808` | `#B95100` | `#256F3A` | `#0064D9` | `#046C7A` | `#5D36FF` | `#A100C2` | `#1D2D3E` | `#45484A` |
| Evening | `#FD3535` | `#FF8F8F` | `#FFC933` | `#BDE986` | `#A6E0FF` | `#64EDD2` | `#D3B6FF` | `#FF8AF0` | `#F2F2F2` | `#D8D8D8` |

Shell: Horizon pages list no separate shell color (app headers use the base color). Quartz Light: shell header `#354A5F`, brand/links `#0A6ED1`, text `#32363A`; see its page for the rest.

### Semantic colors (value states)

States: Regular/neutral (default of all elements), Good/positive (success), Warning/critical, Bad/error (negative), Information (highlight).

- Use a semantic color only to convey its value state: status highlighting, form field validation, message handling, control value states. Never for decoration.
- A UI element has only one value state at a time.
- Use foreground values for text and icons, background values for surfaces behind status content.
- Some components use lighter semantic colors without a value state (for example Approve/Reject buttons).
- Never rely on color alone: pair status color with text (object status) and/or a semantic icon; icons must be recognizable by shape, not color.

### Industry-specific (indication) colors

- Use only when an industry convention defines color meaning; otherwise semantic colors.
- No predefined meaning: define it per color, always add text, use consistently.
- Supported only by tables and object status.
- Never mix semantic and indication palettes in one element; both are themed independently, so overlapping hues may differ.

### Contrast minimums (standard themes)

| Against background | Min. ratio |
|---|---|
| Text | 4.5:1 |
| Large text (18 pt / 24 px regular, or 14 pt / 19 px bold) | 3:1 |
| Icons similar to text / to bold text | 4.5:1 / 3:1 |
| Graphical objects (charts) and visual details identifying a UI element and its state | 3:1 |

Exempt: disabled (not read-only) elements, decorative elements, logos.

Source: [Colors](docs/foundations/visual/colors-overview.md), [Morning Horizon](docs/foundations/visual/colors/morning-horizon.md), [Evening Horizon](docs/foundations/visual/colors/evening-horizon.md), [Quartz Light](docs/foundations/visual/colors/quartz-light-colors.md), [Belize](docs/foundations/visual/colors/colors.md), [Semantic and Industry-Specific Colors](docs/foundations/best-practices/ui-elements/how-to-use-semantic-colors.md), [Value States](docs/foundations/interaction/states/interaction-foundations-value-states.md)

## Typography

- Typeface **72** (SAP proprietary). Font stack token: `sapFontFamily: "72", "72full", Arial, Helvetica, sans-serif;` (`72` = performance subset, `72full` = full set; Roboto as Android fallback).
- Font files: SAP Theming Base Content repo or the UI kit. 72 Semibold Duplex: bolder than Regular at the same width; for action text, pairs with Horizon's heavier icons. No monospace variant is documented here.
- Headlines H1–H6: page, object header, list, form, table, chart titles. Horizon: **72 Bold** by default, **72 Black** for key titles. Quartz: regular weight by default.

**Horizon type scale (theme tokens, SAP Theming Base Content 11.36.5):** `sapFontHeader1Size`
3rem (48px), `…2` 2rem (32px), `…3` 1.5rem (24px), `…4` 1.25rem (20px), `…5` 1rem (16px), `…6`
0.875rem (14px); `sapFontSize` 0.875rem, `sapFontSmallSize` 0.75rem, `sapFontLargeSize` 1rem.
Use these for Horizon. The table below is the Quartz scale from the Quartz typography page.

Quartz type scale (values from the Quartz page; the Horizon page links a live example without listing values):

| Style | px | rem | Use |
|---|---|---|---|
| Header 1 | 36 | 2.25 | Top-level titles |
| Header 2 | 24 | 1.5 | |
| Header 3 | 20 | 1.25 | |
| Header 4 | 18 | 1.125 | |
| Header 5 | 16 | 1 | |
| Header 6 | 14 | 0.875 | |
| Large text | 16 | 1 | Stand-out text, e.g. title in a standard list item |
| Medium text | 14 | 0.875 | **Default** for controls: buttons, inputs, tables, trees |
| Small text | 12 | 0.75 | Exceptions only: timestamps, units. Never main UI text |

Rules:
- Line height: none set by default (auto) on controls, since it affects padding and alignment. Use **1.5** for long continuous or wrapped text (text area, feeds).
- KPIs / display numbers may use custom sizes and weights; respect hierarchy and accessibility.
- Light weights only at large, clearly visible sizes; never for small text or labels. For far-viewing large displays, emphasize key info in bold.
- Product lines may define their own type scale.

Source: [Typography – Horizon](docs/foundations/visual/typography/typography-horizon.md), [Typography – Quartz](docs/foundations/visual/typography/typography.md)

## Iconography

- Formats: **SVG is the default** in Horizon; icon font fully supported (Quartz default). SAP icon font: SAP Theming Base Content / OpenUI5, Apache 2.0.
- Sizes (Horizon): base **16px** (buttons, inputs); min **12px** for dense areas (tables, checkboxes); max **48px** for standard components (avatars, tiles, highlight areas).
- Grid: 16x16px container with safe-zone margins; pixel-grid aligned.
- Quartz: 1px stroke and 1px radius at 16px (scale x2 at 32px).
- Color roles: interactive, inverted (on brand/dark surfaces), non-interactive, marker, rated/unrated, semantic (negative/critical/positive/information/neutral).

Do: navigation cues, draw attention to primary actions, save space in toolbars/tables, add a second channel to color-coded info.
Don't: replace essential text labels, decorate, explain complex concepts, overcrowd ("icon fatigue").

Icon-only rules:
- Icon-only controls are acceptable where space is tight (toolbars, tables) and the metaphor is clear; give every one an accessible name (`aria-label`/tooltip).
- Icons that convey meaning need accompanying text or label; hide decorative icons from assistive tech.
- Keep meaning consistent across LTR/RTL; flip directional arrows, never logos; avoid culture-specific symbols.

Source: [Iconography – Horizon](docs/foundations/visual/iconography/iconography-horizon.md), [Iconography – Quartz](docs/foundations/visual/iconography/icons.md)

## Spacing, layout width and density

Responsive spacing: padding and margin of header/content areas and space between components (tables, forms) adapt per breakpoint. The docs give the breakpoints but no padding values (values live in SAPUI5 responsive padding classes).

| Size | Width |
|---|---|
| S | ≤ 599px |
| M | 600–1023px |
| L | 1024–1439px |
| XL | ≥ 1440px |

- Built into SAP Fiori elements; freestyle apps must apply it themselves.
- Optional letterboxing caps UI width at **1280px** (also the dynamic page layout-actions breakpoint).
- Overview page card grid: **1rem** stable gap, min card width **20rem**.
- Base unit: **1rem = 16px**; size everything in rem.

Content density:

| | Cozy | Compact |
|---|---|---|
| For | Touch devices | Mouse + keyboard |
| Touch target / height | **2.75rem (44px)** | Rows and toolbars **2rem (32px)**; controls visually smaller |
| Font size / spacing | Same / larger | Same / reduced |

- Detect touch support and set density at app level (SAPUI5: classes `sapUiSizeCozy` / `sapUiSizeCompact`). Set it explicitly; component defaults differ.
- Phone/tablet: always cozy. Desktop: compact (or user preference).
- Hybrid devices (touch + mouse/keyboard), **recommended product default on any stack**: offer both; default to compact for high information density, cozy for spacious layouts; let users override persistently.
- Hybrid devices, **SAP Fiori launchpad fallback** (runtime rule when the app supports both and no user preference exists): cozy. Only relevant inside the launchpad.
- **Never mix cozy and compact in the same page or hierarchy.**

Source: [Responsive Spacing System](docs/page-types/page-layouts/spacing.md), [Letterboxing](docs/page-types/page-layouts/letter-boxing.md), [Dynamic Page Layout](docs/page-types/page-layouts/dynamic-page-layout.md), [OVP Fixed Card Layout](docs/page-types/floorplans/overview-page-ovp/overview-page-fixed-card-layout.md), [Content Density](docs/foundations/visual/cozy-compact.md)

## Shadows and corner radii

Content shadow levels (Horizon; shadows ship with components, values come from theme tokens):

| Level | Used by |
|---|---|
| 0 | Overview page content |
| 1 | Action sheet, floating footer, menu |
| 2 | Popover, message toast, notifications |
| 3 | Dialog |

- One distinct shadow per level; interaction and text shadows ship with components.
- No shadow CSS values or container radii are documented; take them from theme tokens (e.g. `sapButton_BorderCornerRadius`) in SAP Theming Base Content.

Source: [Shadow Concept](docs/foundations/visual/shadow-concept.md), [Design Tokens](docs/foundations/visual/design-tokens.md)

## Design tokens and theming

Token hierarchy:

| Tier | Example | Use |
|---|---|---|
| Internal reference | DNA / theme reference colors | **Never in component CSS**; change per theme |
| Main / base | `sapBrandColor`, `sapBaseColor`, `sapHighlightColor`, `sapTextColor` | Quick theming; feed many component tokens |
| Component | `sapButton_Background`, `sapButton_Emphasized_Background`, `sapField_BorderColor` | Detailed theming; names stable across all themes |

- Token = name + value (any CSS value or another token) + type (color, font-size, dimension, corner-radius, ...).
- Naming: `sap` + Component or semantic name (PascalCase) + `_Variant` + `_State` + `_Usage`, e.g. `sapButton_Emphasized_Hover_Background`. Input controls share "Field", buttons/menus/tokens share "Button".
- Token names match 1:1 the theming variables in SAP Theming Base Content (github.com/SAP/theming-base-content), shipped as CSS variables, LESS, SASS and JSON, so any stack can consume them.
- Theming is top-down: **quick theming** (logo + brand/base colors; a tonal palette is recalculated) then **detailed theming** (individual component tokens, incl. selected/active states). SAP's tool is the UI theme designer.
- Custom theme on any stack: override main/base tokens first, component tokens only where needed; no hard-coded hex in components; one token set, values per theme.

Source: [Design Tokens](docs/foundations/visual/design-tokens.md), [Theming](docs/foundations/visual/theming.md)

## UX illustrations

| Size | Dimensions | Use |
|---|---|---|
| L (Large) | 320x240px | Full-screen, maximum impact |
| M (Medium) | 160x160px | Dialogs, modal windows |
| S (Small) | 128x128px | Compact elements, medium cards |
| XS (ExtraSmall) | 45x45px | Limited vertical space |

- Use with the illustrated message component; always pair with clear, solution-oriented text. Main use: empty states.
- Don't use for warnings or blocking messages, data, complex explanations, functions/statuses (use icons), or decoration.
- Naming: library prefix (`sapIllus`) + use case + size (`Large`, `Medium`, `Small`, `ExtraSmall`).

Source: [UX Illustrations](docs/foundations/visual/ux-illustrations.md)

## Motion

| Category | Duration | Use |
|---|---|---|
| Fast | ~100–200ms | Clicks, hover, small fades |
| Moderate | ~200–500ms | New table row, content update, state switch |
| Slow | > 500ms | Loops only: busy indicator, placeholder loading |

| Easing | cubic-bezier | Use |
|---|---|---|
| Linear | — | Constant speed |
| Ease-in | `(0.5, 0, 1, 1)` | Elements entering / starting an action |
| Ease-out | `(0, 0, 0.5, 1)` | Elements leaving / coming to a stop |
| Ease-in-out | `(0.35, 0, 0.35, 1)` | Balanced transitions |

- Small elements move faster, large ones slower. Motion only for function, never pure effect; tasks must work without it.
- Support 4 animation modes: Full, Basic (no decorative), Minimal (essential only), None.

Source: [Motion Design](docs/foundations/interaction/motion-design-overview.md)

## Chart color palettes

| Palette | Purpose | Tokens | Morning Horizon base values |
|---|---|---|---|
| Qualitative | Distinguish series/categories, no meaning; use in order | `sapChart_OrderedColor_1`…`_12` | `#168EFF`, `#C87B00`, `#75980B`, `#DF1278`, `#8B47D7`, `#049F9A`, `#0070F2`, `#CC00DC`, `#798C77`, `#DA6C6C`, `#5D36FF`, `#A68A5B` |
| Sequential | High to low values (darker = higher); 12 colors x 9 tints/shades | `sapChart_Sequence_1`…`_12`, `_Plus1..`, `_Minus1..` | Derived from ordered colors |
| Semantic | Good / bad / critical / neutral; 9 tints each | `sapChart_Good`, `_Bad`, `_Critical`, `_Neutral`; `sapChart_Sequence_Bad` etc. | Bad `#F53232`, Critical `#E26300`, Good `#30914C`, Neutral `#758CA4` |

Rules: SAP chart palette colors only; one palette per chart; token names, not hex; max 5–6 shades per level; no color for forecast/actual/target (use semantic patterns).

Source: [Chart Color Palettes](docs/foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md), [Values and Names](docs/foundations/best-practices/ui-elements/charts-vizframe/values-and-names.md)
