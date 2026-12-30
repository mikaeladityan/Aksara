# Platform implementation

## Shared intent

Use [SAP Layout Basics](docs/v26-4/foundations/adaptive-layout/layout-basics.md), [Typography](docs/v26-4/foundations/typography.md) and [Accessibility](docs/v26-4/foundations/accessibility.md).
Map typography by purpose, such as title, body and label. Use existing semantic colors for surface, text, emphasis and status.
Pair status color with words or a meaningful symbol. Check contrast in every supported theme.
Preserve readable hierarchy under text scaling, long translations and right-to-left layout when supported.

## Native Android

- Inspect whether the application uses Compose or Views. Reuse its current design system and dependencies.
- Follow [Android list-detail guidance](https://developer.android.com/develop/ui/compose/layouts/adaptive/list-detail) when using Compose. Check the installed library version before naming APIs.
- Use available window classes for adaptive panes. Account for system bars, display cutouts, hinges and the input method.
- Start from SAP's 4dp and 8dp spacing rhythm. Typical outer margins are 16dp compact and 24dp on larger windows.
- Aim for 48 × 48dp touch areas with 8dp separation. Expand hit areas without overlap. Use scalable text.
- SAP maps its 72 typeface to the Material type hierarchy. Use the application's licensed fonts and theme roles.
- Integrate with system Back. Distinguish dismissing an overlay, navigating to the previous destination and navigating Up in the hierarchy.
- Check TalkBack reading order, role, selected state, action labels, focus and announcements. Test rotation and supported state restoration.

## Mobile web adaptation

Use these mappings for both phone and tablet in the browser. Keep the host application’s web implementation and translate Android interactions using actual available space.

| Native intent | Web implementation | Check |
| --- | --- | --- |
| Adaptive panes | Reuse responsive breakpoints and layout primitives. Keep one logical selection. | Resize across the desktop transition without duplicating controls or losing work. |
| App bar and destinations | Use existing shell, named navigation, real links and current-page semantics. | Deep links and browser Back and Forward retain their meaning. |
| Object cell | Use a list with a named detail link and separate sibling action controls. | No nested interactive targets. Keyboard order follows visible content. |
| Full-screen dialog | Use the project's accessible dialog or a dedicated route for navigable work. | A modal contains focus, supports safe dismissal and restores focus. A route has a title and meaningful focus. |
| Save and feedback | Use semantic form submission, associated field errors and a status region. | Enter and tap submit once. A failure remains accessible after focus moves. |

Use CSS units and project tokens. Avoid mechanically converting Android dp thresholds to CSS pixels.
Prefer comfortably spaced touch targets. Check [WCAG 2.2 target size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html) separately.
Its AA criterion uses 24 × 24 CSS pixels with defined exceptions, including spacing.
Check [reflow](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html) at 320 CSS pixels for vertical content.
Keep essential two-dimensional scrolling local to content that needs it.
Keep zoom available. Check browser chrome, safe areas, virtual keyboard and fixed bars for obscured fields and focus.
Keep route state shareable where appropriate. Keep sensitive input out of URLs.
Avoid intercepting browser history solely to imitate a native interaction.
