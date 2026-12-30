# Mobile guidance for phones and tablets

The current mobile patterns come from SAP Fiori for Android. For native Android, apply the [shared workflow](../shared/workflow.md) with the modules below. For a browser on phone or tablet, use the [responsive guide](../web/responsive.md#android-patterns-on-the-web) and the relevant decision modules below.

## Local sources and visual checks

1. Use the [offline index](docs/INDEX.md) or the local links in each module. Read the relevant usage conditions and adaptive behavior for the target window. Match the project's edition when specified.
2. Read the filenames in the relevant section. [Resolve those files](../scripts.md#media-on-demand) with the `android` platform. Open the returned paths with an image viewer, including relevant carousel slides for phone and tablet. For example, compare the [List-Detail anatomy](docs/v26-4/layouts/list-detail/list-detail-overview.md#anatomy) with the pane diagram in that section. Check hierarchy, selection, action placement and what changes across sizes.
3. For motion, play the GIF or inspect successive frames in a viewer that supports animation. Some GIF files contain a single frame. Check the frame count in the [manifest](docs/manifest.json) before inferring motion. Use written specifications for exact dimensions and interaction rules. A caption alone cannot confirm an appearance, and a still frame cannot establish a transition.
4. Cite the local article, heading and visual used for consequential choices. If a viewer or example is unavailable, mark the visual check pending. When online access is allowed, consult the linked SAP source for missing coverage or edition checks. Respect text-only and offline choices. Identify any fallback edition and keep unverified conclusions provisional.

## Native Android scope

Inspect the target module, Android project instructions, Compose or Views implementation, installed SDK and dependencies, supported windows, input methods, state owner and navigation. Reuse the app's controls, theme and resources. Use [native platform guidance](platforms.md#native-android) for dimensions, typography, accessibility, insets and system Back. Web floorplans, HTML assets and browser checks do not govern native screens.

| Decision | Read when needed | Check |
| --- | --- | --- |
| List, detail, comparison or dashboard | [Layouts and navigation](layouts.md) | Decide which content must be adjacent. Preserve the record and return position across window changes. |
| Find, filter or sort | [Search and filter](actions.md#search-and-filter) | Trace pending and applied criteria, cancellation, scope and accurate counts. |
| Create, edit or decide | [Actions and forms](actions.md#create-and-edit) | Check field order, visible errors, dirty dismissal and duplicate prevention. |
| Loading, failures, interrupted writes | [State and recovery](actions.md#state-and-recovery-checks) | Verify the authoritative result and the permitted next action. |

For business processes drawn from the shared library, translate the task and transitions into Android patterns.

## Review and evidence

For prototypes annotate the [hierarchy](../shared/discovery.md#hierarchy) in compact and expanded frames where supported. For existing screens record the baseline. Use the project's native tests and an available device or emulator with [scoped or full checks](verification.md). Verify Back, rotation, text scaling, TalkBack, keyboard occlusion and supported state restoration. For an [audit](verification.md#audit-and-report), trace the affected task and its hierarchy before ranking findings. Distinguish previews and static checks from observed native interactions.
