# Page Catalog: from a request to a page type

Use this at Workflow step 2 to classify the request. Find the user's goal (the verb, not the
noun) and the shape of the data, pick the page type, and open its blueprint in `blueprints/`. The goal comes from the *Task and outcome* row of [discovery](shared/discovery.md), the data shape, volume and frequency from its *Users and context of use* and *Elements, data and permissions* rows.
When more than one floorplan fits, identify the task requirement that distinguishes them. Read the usage section in the SAP page of each candidate that has one here before you pick (`SKILL.md`, Workflow step 2). Cite an applicable project decision.
Choose the floorplan that best supports the role’s primary task. Explain what the alternative would make easier and what the role would lose. Ask about the work only if an unresolved business condition would change the choice. A reversible layout decision can proceed with an explicit assumption and a render check. Decide first by the task in the §2 *Check* column: processing assigned items one by one, or finding records across a collection. When the evidence does not separate the options, choose the one whose wrong case is cheaper to discover and reverse, usually the *Usually* option in §2. State the assumption, put the separating fact (often the volume) in *Reconsider when* and ask for that fact, never for the floorplan.

## 1. Decide by the user's goal

| The user wants to… | Data shape | Page type | Blueprint |
|---|---|---|---|
| See what needs attention for their role and react fast | Several topics, a few items each | Overview page | `blueprints/overview-page.md` |
| Find items in a large set with filters, then act on them | Many items of one type | List report | `blueprints/list-report.md` |
| Work through a predefined set of items (to-dos, approvals, a queue) | A known, bounded set; filters not needed | Worklist | `blueprints/worklist.md` |
| Investigate a pattern across dimensions and inspect or act on the contributing records on the same page | Measures by dimension and the underlying records | Analytical list page | [Analytical list page](blueprints/analytical-list-page.md) |
| See, edit, or create one object and its parts | One object, many fields and child tables | Object page | `blueprints/object-page.md` |
| Create or edit something long or unfamiliar in 3–8 steps | One object, dependent steps | Wizard | `blueprints/wizard.md` |
| Jump straight to one known object (ID, barcode, scan) | One object found by key | Initial page | `blueprints/initial-page.md` |
| Browse a list and see details side by side (list → detail → sub-detail) | Items plus their objects | Flexible column layout (list report or worklist + object page) | `blueprints/flexible-column-layout.md` |
| Anything else: settings, a simple form, a static info page, a small tool | Content blocks | Dynamic page | `blueprints/dynamic-page.md` |

Sources: [When to Use Which Floorplan](docs/page-types/floorplans/when-to-use-which-floorplan.md),
`floorplans-and-layouts.md`

## 2. Common requests

Map casual requests (Indonesian and English) to the table above. When the phrase is ambiguous,
look for the condition in the Check column in the project brief, contracts or current workflow.

| Request (examples) | Usually | Check |
|---|---|---|
| "halaman daftar pesanan / produk / pelanggan", "orders list", "data table with filters" | List report | A small set the role processes item by item (approve, complete, delegate) → worklist. A small set that is only browsed is not a worklist ([Worklist](docs/page-types/floorplans/work-list.md): "not work items") → a table in a dynamic page |
| "approval", "antrian", "inbox tugas", "to-do", "my tasks", "pending requests" | Worklist (+ object page for each item) | Must the user filter a large set? → list report |
| "dashboard", "beranda manajer", "ringkasan", "home page for <role>" | Overview page when a role needs several topics at a glance | Use the task in §1. Investigating which records explain a figure in place → analytical list page. One object's measures → object page. Processing a queue → worklist. Finding records → list report. Launching apps → launchpad (out of scope). |
| "laporan", "analisis penjualan", "report with charts", "drill down" | Depends on what the reader does with the figures | Finding, filtering or exporting records → list report. Exploring a measure by different dimensions and inspecting the underlying items in the same view → [analytical list page](blueprints/analytical-list-page.md). If the task is unclear, use the [question in §1 of Dashboards](dashboard.md#1-start-from-the-question). |
| "halaman detail", "lihat / ubah pelanggan", "profile of supplier", "order detail" | Object page | About 8 fields or fewer → dialog or inline |
| "form tambah / buat <objek>", "create product page" | Object page in create mode, or a create dialog for fewer than 8 required fields | Check familiarity, dependencies and the need to revisit fields. An unfamiliar setup with 3–8 meaningful steps may fit a [wizard](docs/ui-elements/wizard.md#when-to-use-the-wizard-floorplan). Experienced staff updating fields in any order need direct access to the sections. |
| "pendaftaran bertahap", "onboarding form", "checkout steps", "setup wizard" | Wizard | 2 steps or a familiar daily task → object page or dialog |
| "cari berdasarkan nomor", "scan barcode lalu buka", "enter ID" | Initial page | Search returns a list → list report |
| "list kiri detail kanan", "master-detail", "split view" | Flexible column layout | Check the [parent–detail relationship](docs/page-types/page-layouts/flexible-column-layout.md#usage). Supporting material for the same task may fit dynamic side content. Independent dashboard panels do not establish a drilldown. Plan the one-column phone route. |
| "pengaturan", "settings", "preferences", "profil saya" | The user's own preferences (appearance, language, notifications) → Settings dialog, without leaving the current context ([Settings](docs/ui-elements/settings.md)). App or business configuration → dynamic page with form content blocks | Trace what the setting changes and for whom. Ask if that scope remains unknown. A complex object with sections → object page |
| "beranda seperti launchpad", "grup tile aplikasi", "app launcher", "home page with tiles" | Out of scope: a home page whose job is launching apps is the SAP Fiori launchpad, the platform shell that hosts apps. Its guidelines are not part of this skill | Say so, then say what is covered and when it fits: an overview page, when the role needs information and tasks at a glance (cards carry that content, never launch tiles). Use the documented entry task. Clarify it only if the evidence leaves the product scope unresolved. A page of tiles built outside a launchpad is not a Fiori floorplan: build it only as a stated exception, from the [Tile](docs/ui-elements/tile.md) and [Shell Bar](docs/ui-elements/shell-bar.md) pages, and mark what no page in the skill covers (tile groups, app finder, personalization) as unverified |
| "halaman login", "landing page", "marketing site" | Out of scope for Fiori floorplans | Say so. Login usually belongs to the platform (launchpad, identity provider). For a public marketing page, Fiori is the wrong system. |

## 3. Compositions

Many requests are an app, not a page. Name every page and how they link:

- **List → detail:** list report (or worklist) → object page. Use the flexible column layout
  when successive selections reveal enough related detail to justify keeping two pages visible. Apply the [usage exclusions](docs/page-types/page-layouts/flexible-column-layout.md#usage), including very little additional information. With a small read-only summary, keep the simpler full-screen return path unless a representative task shows a benefit from concurrent views.
- **Approve items:** worklist → object page. Approve/Reject sit in the object page header
  toolbar, or in the footer when the user must review the whole page first. For repeated work, confirm the outcome and restore the filtered queue. For a direct entry, show the outcome and a meaningful route onward. Follow the actual handoff contract.
- **Create:** list report "Create" → object page in create mode, a create dialog for fewer than
  8 required fields, or a wizard for a long, unfamiliar task.
- **Overview → work:** link the card to the task it starts. Open a filtered list report for a set of records,
  an object page for one record, or an [analytical list page](blueprints/analytical-list-page.md) to investigate
  what drove a change. Carry the applicable period and filters into the destination.

Plan the whole task and its return paths. On the mockup route, show the priority task through its outcome at the agreed review point.

## 4. Write the classification

Put this in the page plan:

```text
Page type : <type>, because <goal + data shape in one line>
Decision  : <deciding trade-off or agreed project pattern>
Flow      : <other pages in this app and how they link, if any>
```

Enter the page type as the first row of the [decision record](human-centred-workflow.md#record-a-decision-with-its-source).
