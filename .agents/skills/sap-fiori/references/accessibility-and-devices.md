# Accessibility and devices for Fiori Web

How to make a Fiori web screen pass WCAG 2.2 AA and behave well on iPhone, iPad, and Mac. Use
it with the accessibility rules in `rules.md` §9 and the component pages' own Accessibility
sections.

- **WCAG 2.2 AA is the floor.** It is also Horizon's own target.
- Use Fiori content density, theme and component guidance on every web device. Browser-specific
  checks cover input zoom, viewport insets, keyboard behavior and system preferences.

## Contents

1. Precedence and reporting
2. WCAG 2.2 criteria Fiori screens often miss
3. Touch and browser compatibility
4. Accessibility in the page plan and mockup
5. Verification

## 1. Precedence and reporting

- **A WCAG 2.2 AA failure is always a 🔴 Violation, even when a project rule causes it.**
  - **When building:** before you follow a project rule that would fail AA, ask the user. Quote
    the rule and name the criterion.
  - **When auditing:** report the finding as a violation, cite the WCAG criterion, and name the
    project rule that causes it.
- Cite the criterion number in findings and checklists, for example "WCAG 2.4.11", next to
  the Fiori page.
- **Never say a screen "is WCAG compliant" or "accessible".** Automated checks catch only part
  of the problems. Say what you checked (inspector results, keyboard pass, screen reader) and
  what stays unverified.

## 2. WCAG 2.2 criteria Fiori screens often miss

| WCAG | Fiori situation | Rule |
|---|---|---|
| **1.4.3** Contrast (Minimum), AA | Status text colored with element colors | Status text uses `sap*TextColor` tokens. `sap*ElementColor` is for icons, borders, and charts (3:1). `#E76500` on white is 3.36:1, so it fails as 14px text; `sapCriticalTextColor` `#B44F00` is 5.17:1. |
| **1.4.11** Non-text Contrast, AA | Field borders, focus ring, selected rows, toggles | 3:1 applies to the visual cues needed to identify a control and its state (a field's boundary, the focus ring, a selected or toggled state), not to every edge: a button identified by its readable label needs no contrasting border. Keep the theme tokens anyway (`sapField_BorderColor` `#556B81` is 5.5:1; focus `sapContent_FocusColor` `#0032A5`, 2px); do not lighten borders or replace the focus ring. |
| **2.4.7** Focus Visible, AA | Custom controls on non-UI5 stacks | Every interactive element shows the Fiori focus ring (2px solid `sapContent_FocusColor`, dotted in high-contrast themes). Never `outline: none` without a replacement. |
| **2.4.11** Focus Not Obscured (Minimum), AA | Sticky header title, anchor bar, table toolbar and column headers, sticky footer toolbar | Set `scroll-padding-top` and `scroll-padding-bottom` on the scroll container to the height of the sticky parts, so a focused field is never hidden behind them. Check by tabbing through the page. |
| **1.4.10** Reflow, AA | Wide tables, filter bars, toolbars at S | At **320 CSS px** the page has no horizontal scroll. Tables scroll or pop in inside their own container (two-dimensional data is exempt); toolbars overflow into a "…" menu. |
| **1.4.4** Resize Text, AA · **1.4.12** Text Spacing, AA | Compact rows fixed at 32px | Use `min-height`, never fixed `height`, on rows, toolbars, and buttons. Text must survive 200% zoom and increased line, letter, and word spacing without clipping. |
| **2.5.8** Target Size (Minimum), AA | Compact icon buttons, checkboxes, row action icons | At least 24×24 CSS px, or enough spacing around a smaller target. Compact controls (26px) pass; icons alone do not. Touch: see section 3. |
| **2.5.7** Dragging Movements, AA | Row reordering, drag and drop, column resizing, card rearranging, sliders | Offer a single-pointer alternative (tap or click, no drag): select, then Move Up/Down; layout action buttons; an input next to the slider. A keyboard path alone does not meet 2.5.7; check it separately (2.1.1). Exceptions: dragging that is essential, or that the user agent provides (a native scrollbar). |
| **1.4.13** Content on Hover or Focus, AA | Custom tooltips and other content that appears on hover or focus | For author-created content: dismissable without moving the pointer or focus (Escape is the usual way; not needed when it reports an input error or obscures and replaces nothing), hoverable, and persistent until dismissed or no longer relevant. Native `title` tooltips are controlled by the browser and exempt. Popovers opened by a click are not hover content. |
| **2.2.1** Timing Adjustable, A · **4.1.3** Status Messages, AA | Message toast | Toasts only confirm success that needs no action; they never carry errors. The same result must stay available without the timer (the updated row, status, or page, or a message the user can reopen); a toast is never its only record. Keep the toast visible while it is hovered or focused, and announce it through a live region (the Invisible Message control or `aria-live="polite"`). |
| **3.3.7** Redundant Entry, A | Wizard, multi-step create, Save and New | Do not ask again for data entered earlier in the same process. Prefill it, or offer a choice ("Same as delivery address"). Exceptions: re-entry that is essential, needed for security (confirming a password), or asked because the earlier data is no longer valid. |
| **1.3.1** Info and Relationships, A · **4.1.2** Name, Role, Value, A | Tables, forms, value states, selection | Use real table headers (`th` with `scope`, `aria-sort` on sorted columns). Give row selection checkboxes a name ("Select order ORD-24081"). Put radio groups in `fieldset` with `legend`. Mark required fields programmatically (`aria-required`). Link value-state text to its field (`aria-invalid` + `aria-describedby`). |
| **2.4.3** Focus Order, A | Dialogs, popovers, dynamic page header, saving | Focus follows the visual order. Dialogs trap focus and return it to the trigger, also when script closes them. Never `disabled` on the focused control (busy states use `aria-disabled` and read-only): focus would fall to the page. Initial focus follows the floorplan's rule. |
| **3.3.1** Error Identification, A · **3.3.3** Error Suggestion, AA | Field validation | Say what is wrong and how to fix it, on the field and in the message popover ("Enter a quantity of 1 or more"). |
| **1.3.4** Orientation, AA | Phone and tablet layouts | Never lock orientation, unless one orientation is essential (rare in business apps). |
| **2.3.3** Animation from Interactions, AAA (cheap, do it) | Fiori animation modes Full, Basic, Minimal, None | Map `prefers-reduced-motion: reduce` to Minimal: keep essential state changes, drop movement. |

Sources: [WCAG 2.2](https://www.w3.org/TR/WCAG22/),
[Colors](docs/foundations/visual/colors-overview.md),
[Focus States](docs/foundations/interaction/states/interaction-foundations-focus-states.md),
[Message Toast](docs/ui-elements/message-toast.md),
[Invisible Message](docs/ui-elements/invisible-message.md),
[Invisible Text](docs/ui-elements/invisible-text.md),
[Motion Design](docs/foundations/interaction/motion-design-overview.md), SAP Theming Base
Content 11.36.5 (token values)

## 3. Touch and browser compatibility

### 3.1 Touch targets and density

- Choose the density by device and input, not by screen width
  ([Content Density](docs/foundations/visual/cozy-compact.md)):
  - inside a host that sets the density (SAP Fiori launchpad, a shell, the project's app frame),
    inherit it; the launchpad enforces cozy on phones and tablets;
  - touch devices get **cozy**, with a default touch area of **44×44 CSS px** (2.75rem);
  - mouse and keyboard devices get **compact** (`sapElement_Compact_LineHeight` 2rem rows,
    26px controls);
  - hybrid devices (touch plus mouse) get a user preference for cozy or compact, default cozy
    (compact if the product needs high information density).
- Without a host or a saved preference, detect the input with the media queries below as the
  fallback. Set the density once at the app level. Never mix densities on one page.

```css
@media (pointer: coarse) { :root { /* cozy: 44px targets */ } }
@media (pointer: fine)   { :root { /* compact */ } }
```

### 3.2 Input text is 16px on touch devices (skill standard)

Safari on iPhone and iPad zooms the whole page when the user taps an input whose text is
smaller than 16px. Fiori's default text is 14px. **This skill's standard:** on touch devices,
text inside `input`, `select`, and `textarea` is **1rem (16px)**. Labels and all other text
stay at 14px, and desktop/compact inputs stay at 14px.

This is a built-in standard of the skill. Do **not** list it under "Differences from Fiori".
Never "fix" the zoom by disabling zoom.

```css
@media (pointer: coarse) { input, select, textarea { font-size: 1rem; } }
```

### 3.3 Zoom and the viewport

```html
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
```

Never use `user-scalable=no` or `maximum-scale=1` (WCAG 1.4.4).

### 3.4 Safe areas (iPhone, iPad)

- **Sticky footer toolbar:** with `viewport-fit=cover`, the home indicator overlaps it. Pad it
  inside, with `padding-bottom: max(0.5rem, env(safe-area-inset-bottom))` on the footer itself,
  not as a margin or on an outer wrapper, so its buttons sit fully above the inset. Check the
  gap between the buttons and the inset in the 390px screenshot.
- **Sticky header in landscape:** pad it with `env(safe-area-inset-left/right)`.
- **Dialogs and toasts at the bottom:** keep them above the inset.

### 3.5 Hover and pointers

- Put hover styles inside `@media (hover: hover)`, so a tapped button on iPad does not stay in
  its hover look.
- Nothing works by hover alone. Tooltips never carry essential information (already a Fiori
  rule), so a touch user loses nothing.

### 3.6 Keyboards on touch devices

| Field | Attributes |
|---|---|
| Quantity, integer | `inputmode="numeric"`, plus `pattern="[0-9]*"` if needed |
| Amount, price | `inputmode="decimal"` (the locale decides the separator) |
| Email | `type="email"`, `autocomplete="email"` |
| Phone | `type="tel"`, `autocomplete="tel"` |
| Search | `type="search"`, `enterkeyhint="search"` |
| Name, address | Matching `autocomplete` tokens (`name`, `street-address`, `postal-code`) |
| Every single-line text field | `enterkeyhint` that says what Enter really does. `next` only when Enter moves to the next field (handle it in script and stop the form from submitting); on the last field `done`, or `go`/`send` when Enter submits. In an edit form, Enter must not save by accident: Save is a button press. |

### 3.7 System settings

| Setting (Apple name) | Media query | Do |
|---|---|---|
| Dark Mode | `prefers-color-scheme: dark` | Morning Horizon stays the default. When the app offers an "automatic" theme, follow the system: Evening Horizon in dark. |
| Increase Contrast | `prefers-contrast: more` | In automatic theme mode, switch to Horizon High Contrast White or Black. A dark theme never replaces high contrast. |
| Reduce Motion | `prefers-reduced-motion: reduce` | Use Fiori animation mode Minimal: keep state changes, remove movement and scaling. |
| Forced colors (Windows) | `forced-colors: active` | Do not fight it. Keep real borders on controls and focus, and do not encode state in background color only. |

### 3.8 Screen readers on Apple devices

VoiceOver reads the same semantics as other screen readers. Landmarks, one `h1`, ordered
headings, names on icon-only buttons, and live regions make the rotor (headings, landmarks,
form controls) usable.

Sources: [Content Density](docs/foundations/visual/cozy-compact.md),
[Theming](docs/foundations/visual/theming.md), SAP Theming Base Content 11.36.5

## 4. Accessibility in the page plan and mockup

The page plan (Workflow step 3) carries an accessibility block:

```text
Headings  : h1 <page title> > h2 <sections / content blocks> > h3 ...
Landmarks : banner (shell), main, navigation (anchor bar / side nav), contentinfo or footer toolbar
Focus     : initial focus on <element>; order: header actions → filters → table toolbar → rows → footer
Names     : <every icon-only button and its accessible name + tooltip>
Announce  : <status messages and their live-region text: result counts, saves, deletions, failures>
Touch     : cozy on coarse pointers, 16px input text, safe-area padding on the sticky footer
```

The mockup shows the focus order as numbers (inspector `--mockup`), so a wrong order is caught
before any code exists.

## 5. Verification

- **Automated:** `scripts/inspect.mjs` checks the following. Each finding names the criterion.
  - no horizontal scroll at 320/390 px
  - a keyboard tab walk: focus visible and not hidden by sticky parts
  - target sizes
  - text contrast
  - accessible names on inputs and buttons
  - `h1` count and skipped heading levels
  - viewport zoom lock
  - 16px input text on touch
  - safe-area padding on the sticky footer
  - pages in dark, high-contrast, and reduced-motion modes
- **Manual, when the user agrees or the environment allows:**
  - A keyboard-only pass through the main task. `inspect.mjs <page> --walk <file> --keyboard` (`scripts.md` §6) performs the steps you list by keyboard and reports a control that Tab does not reach or a key that does nothing.
  - A 200% text resize (browser zoom to 200% at 1280px, or text-only zoom) through the main
    task: no clipped field, label, or action, nothing lost (WCAG 1.4.4). The automated text
    spacing check does not cover it; report it unverified when you could not do it.
  - VoiceOver on the Mac: Cmd+F5, then VO+U for the rotor; check headings, landmarks, and form
    controls.
  - iOS Simulator Safari for safe areas and input zoom.
- **Report:** list what passed, what failed and was fixed, and what stays unverified. For
  example: "not tested with VoiceOver on iOS".
