---
name: sap-fiori
description: 'SAP Fiori UX for a UI plan, screen, or audit: floorplans, actions, states, UX writing. Use with frontend-ui.'
metadata:
  version: '4.3.0'
  compatibility: 'Markdown guidance. Media uses Node 22+ or Bun. Web inspection also requires Chrome, Edge or Chromium. Native checks use the Android project tooling.'
---

# SAP Fiori for Web and Android

**In this repo, read [the project adapter](references/project-adapter.md) first. It wins over this file.**

## Pick the path

Use the built-in [human-copywriter](references/shared/ux-writing.md) when designing or refining a screen ("rapikan"), editing UI text or auditing it. Review the wording in the affected states even when the user does not mention copy. Apply improvements directly in requested designs and edits. For plans and audits, propose exact wording without changing code. Respect visual-only requests, locked text and the scope of selected fixes.

- **Fast** covers a small reversible change with known behavior. For an edit, inspect the affected state, read the specific rule and make only the requested change. For a plan only, describe the edit and its check, then stop. For a wording fix, check the meaning, accessible name, wrapping and neighboring control at the tightest affected width. Recheck each distinct affected rendering. Stop after reporting the result. The full workflow, archive review and inspector matrix are unnecessary for this path.
- **Standard** covers a new screen or a change to layout, navigation, selection scope, contracts, permissions, saving or handoffs. Switch to Standard when a change affects behavior, even if it looks like a label change. Follow the sections below.

## Select the platform

Design each page responsively by default, even when the request omits device sizes. Automatically apply **SAP Fiori for Web on desktop** and **SAP Fiori for Android on phones and tablets**. Include all three layouts without asking for a platform choice or requiring a second skill. Respect a narrower user request or binding project scope.

For a browser or PWA, open the [responsive guide](references/web/responsive.md) first. Plan each layout from the same role, data, grants and state. Use the project's layout breakpoints. If absent, use the Web kit's ranges below as a fallback.

| Layout | Fallback CSS width | Design guidance |
| --- | --- | --- |
| Desktop | 1024 px and above | [Fiori Web](references/web/guide.md) floorplan, hierarchy, controls and keyboard path. |
| Tablet | 600 to below 1024 px | [Fiori Android adaptive layouts](references/mobile/layouts.md) and [actions](references/mobile/actions.md). Choose stacked or adjacent content by useful space and pattern conditions. Check portrait, landscape and split windows. |
| Phone | Below 600 px | [Fiori Android compact layouts](references/mobile/layouts.md) and [actions](references/mobile/actions.md). Prioritize one task at a time, reachable actions and a clear return path. |

Use available layout space, including any project tablet rules, independent of OS and input. For both Android-guided browser layouts, use the [browser mapping](references/mobile/platforms.md#mobile-web-adaptation) and [transition checks](references/web/responsive.md#verify-the-transition). Keep the web stack and browser semantics at all widths.

For a **native Android** target, follow the [native guide](references/mobile/guide.md) at every window size, including expanded windows. If both clients are requested, reuse the business brief and verify each client independently.

## Workflow

An explicit deliverable takes priority over screen scope. By default a request to design a page (such as "Rancang halaman daftar pesanan") means a tested responsive mockup, steps 1–5. Stop there unless implementation was requested. Check project evidence for the order type before using a purchasing example. If ambiguity materially changes the flow, resolve it with the user while continuing independent work.

Use the [shared workflow](references/shared/workflow.md) once per task. Apply the selected guide at each relevant step. Reuse approved decisions and existing project skills. A plan describes the checks. An implementation runs them.

| Requested result | Steps and stopping point |
| --- | --- |
| Explore or clarify | Use [discovery](references/shared/discovery.md). Deliver the brief, applicable rows, role matrix and material questions. |
| Explicit plan, wireframe or sketch only | Complete 1–3. Include a text wireframe for a sketch and mark runtime checks pending. |
| Specific change or selected audit fix | Follow Fast or Standard by impact. For Standard, plan the affected flow, use an approved design or prototype as needed, then build and verify. |
| Direct build without a mockup | Complete 1–3, then 6–8. |
| Page design, mockup or build with preview | Complete 1–5. A mockup ends with the tested preview. For a build continue through 6–8, honoring applicable approval checkpoints. |
| Audit | Use the [Web audit](references/audit.md) with [Android checks](references/mobile/verification.md) for phone and tablet. For native work use the [Android audit](references/mobile/verification.md#audit-and-report). Report prioritized findings with evidence. Apply only requested fixes. |

## Design authority

Project evidence establishes roles, business rules, data, state transitions and implementation constraints. Use the selected SAP platform guidance for style and UX. The skill version is independent of guideline editions and theme versions. Check the applicable SAP heading and usage conditions before settling a consequential design choice. Prefer the source page over a summary. Mark unavailable evidence and affected decisions provisional.

For phone, tablet and native Android designs or audits, search the [local SAP Android 26.4 articles](references/mobile/docs/INDEX.md). Follow the [visual checks](references/mobile/guide.md#local-sources-and-visual-checks) to open the relevant illustrations and animations before deciding layout or interaction. For both platforms, [resolve the selected images](references/scripts.md#media-on-demand) automatically with `node <skill>/scripts/media.mjs <web|android> <filename> ...` before opening them. Select only the relevant filenames from the article. This reuses verified files and fetches missing images on demand. Respect offline requests with `--offline`. For a text-only install or unavailable image, continue with the written guidance and mark that visual check pending.

Own routine UI decisions within scope. For choices costly to reverse, record the strongest plausible alternative, deciding evidence, tradeoff, reversal condition and observable check. Test reversible assumptions on the rendered task path. Investigate gaps before asking about missing business facts.

### Ask the user about a design conflict

If a binding requirement or approved design conflicts with the selected guidance, cite both, describe the impact and recommend a resolution. Reuse an explicit decision within its scope and record the deviation. For an unresolved conflict ask the user and continue independent work. Preserve unrelated UI. Library defaults and neighboring screens alone do not authorize exceptions. For accessibility failures, cite the criterion and offer a conforming option.
