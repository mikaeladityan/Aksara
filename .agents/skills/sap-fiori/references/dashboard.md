# Dashboards: Numbers People Monitor and Decide From

Read §1 when a role needs to monitor, compare or investigate numbers on any floorplan. Use the later sections
for the measures the page will actually show.

Use these questions to discover measure definitions and verify data. Draw thresholds, permissions and freshness limits from the actual business contract. For presentation, read the relevant SAP floorplan, card or chart section and apply its usage conditions. Treat the scenarios below as checks. Record an unsupported design choice as open under [design authority](../SKILL.md#design-authority).

## Contents

1. Start from the question
2. Problems first
3. Comparison and charts
4. Freshness and missing data
5. Check the numbers
6. In an audit

## 1. Start from the question

Before choosing a floorplan, state what the person needs to learn and what they do with the answer. If the
brief, current workflow and project decisions leave that open, ask about the next action. For example,
“When monthly shipments of finished goods rise or fall, what does the planner do next?” Use the answer in
the existing page plan.

- For a trend, ranking or comparison, identify the relationship that should be visible at a glance. A line can
  show movement when comparable dated observations exist, and sorted bars can compare groups. For an exact
  quantity or an item lookup, a labelled value or searchable table may answer the question. Choose the display
  using [§3](#3-comparison-and-charts).
- When comparing many items, such as finished products, group or rank comparable quantities at the level the
  decision needs. Base a ranking on the full permitted, filtered set. Label a top-N view and keep the remaining
  items reachable. A page of recent rows can support a labelled preview.
- If the person needs to explore a measure by period, product or location and inspect the contributing records
  in the same view, read the [analytical list page blueprint](blueprints/analytical-list-page.md) before settling
  the layout. A role overview can show a trend on a card and link to that investigation when it is a separate task.

When planning the measures (Workflow step 3), write this block into the page plan. A measure without a line in it
does not go on the page. Define a measure shown per row once (for example, recommended quantity per
material). Leave individual identifiers and sample values out of the block.

```text
Question : <what the role must know, in their words>
Numbers  : <as few as answer it, in the order the role needs them>
  <name> = <what is counted: which records, which filter, how aggregated> · <unit> · <period, or "now">
           · compared with <previous period | target | normal range | nothing, because …>
Problems : <a rule as a number> → <how the role gets to the affected items> | none, because …
Refresh  : <on load | every N | pushed> · as of <the time the data is from> · old after <time> | fixed with the object
```

Write Problems and Refresh once when the numbers share them, and under a number when it has its own (a KPI that
changes only after an action, a chart that reloads with the filter).

Filled in for the dispatcher of `human-centred-workflow.md`, whose task is to see which deliveries need
intervention today:

```text
Question : Which deliveries need my intervention today?
Numbers  : Late 5 · Open 217 · Delivered 61
  Open      = deliveries planned for today that are not delivered · deliveries · now
              · compared with nothing, because it counts work still to do
  Late      = those of Open whose planned arrival passed more than 30 minutes ago · deliveries · now
              · compared with nothing, because it counts deliveries to act on
  Delivered = deliveries planned for today that are delivered · deliveries · today so far
              · compared with yesterday at the same time
Problems : a delivery more than 30 minutes late → the "Late (5)" tab of the worklist shows those 5
Refresh  : every 60 seconds · as of the time of the tracking data, "Updated 10:42" · old after 5 minutes
```

- Define each number so that two people would count the same records, and say how the numbers relate: parts of
  a whole, a part of another, or independent. Here Late is part of Open, and Open and Delivered add up to the deliveries
  planned for today.
- A number that is read once and does not change while the page is open (the amount on an approval page) takes
  "none" and "fixed". It needs its definition, its unit, and the check of §5, not monitoring behavior.
- Show the measure the decision needs, directly: the gap to the target instead of two values to subtract, a rate
  instead of raw counts when the bases differ, and no more precision than the decision uses.
- The name and the unit stand where the component puts them: the card subtitle, the chart title, the KPI tag
  title. The KPI tags of an analytical list page keep SAP's format (an abbreviated label, no unit on an absolute
  value); the full name and the unit are then in the tag's accessible name and in the card it opens.

### Worked example: an overview with several focuses

If a project already combines workflows in one overview, write the question for each focus. For each card,
name the source and its filters, including what the account can read. Record whether it covers the full
filtered result, a page or sample of it, or whether coverage is unknown. Use that evidence to decide what the
card can claim and what its link preserves. A count or all-clear needs the matching population. A preview
can point to a specific record, with its coverage in the card.

| Focus and task | Source and coverage | Link and account check |
|---|---|---|
| Warehouse: which cycle counts are active in my area? | Cycle count list total for Active status and the warehouses the account can read. Count cycle count records across the full filtered result. | Open the Active list with the same scope. With one active count in Plant A and one in Plant B, an account that reads both sees 2; an account that reads only Plant A sees 1. |
| Purchasing: which PO needs follow-up? | First page of 25 active POs within the account's purchasing scope, newest PO date first. A row with a missed ETA supports a named example. An overdue total requires a query that covers all active POs in scope. | Label the scope “From recent active POs” and open that PO. If the page has no overdue row, offer the tracker. Reserve an all-clear for a complete query. Omit the card for accounts without tracker access. |

For the combined view, place the work the intended role must act on first. Use the actual task assignment
and urgency rules to pick it. Permission to read both focuses establishes visibility. Confirm the person's
responsibilities separately.

## 2. Problems first

For exception monitoring, trace the summary through one actionable exception to its underlying records.

- **A problem is a rule with a number,** written in the plan: "more than 30 minutes late", "stock for fewer than
  10 days", "past its due date". It measures what the role must act on (late deliveries), not a possible cause
  (a scanner that is offline), unless the role acts on the cause.
- **State comes from the thresholds,** not from a value being zero or from the direction of a change: SAP colors
  a KPI by the thresholds defined for it. A trend arrow shows direction only; a rise is good for some measures and
  bad for others (cost, waiting time).
- **Check the comparison.** Identify the values the role must compare and exercise that task at the role's main width. Use the layout and hierarchy of the selected SAP floorplan.
- **The most urgent problem shows at first glance, in the cue the floorplan supports at that width.** On a
  page the role monitors, where L1 has a key fact (a KPI tag: `visual-hierarchy.md` §1), that fact is the number
  that needs attention, not the total; an approval page keeps the measure being authorized. On an overview page,
  whose header carries no KPI, the card that holds the problem comes first in the default layout. On a phone,
  where the blueprints overflow or drop KPI tags, the problem shows in what stays: a tab with its count, the
  status in the rows, or the chart. The other problems are reachable without searching.
- **Flag the problem where its data is,** with the semantic state and a text or an icon, never color alone. A
  value takes a semantic state only from its thresholds, a met target included; without one it stays neutral, so
  the flag stays the strong mark in its block
  ([Semantic Colors](docs/foundations/best-practices/ui-elements/how-to-use-semantic-colors.md)).
- **The way to the affected items is the one the component supports:** a tab or a filter on the same page, the
  popover or card a KPI tag opens, the navigation of a card header. A KPI tag never navigates
  ([Generic Tag](docs/ui-elements/generic-tag.md)). A list that opens from a number shows exactly the records
  it counts, or says as of when it differs; a KPI card shows the same number for the same scope.
- **Where the number goes** is the floorplan's decision: KPI tags in the title bar of a worklist or an
  analytical list page, a key value facet on an object page, the KPI header of an analytical card on an overview
  page, tab counts on a worklist. The blueprints give the limits. Never a row of KPI tiles above a table
  (`ai-defaults.md`).
- **When nothing needs attention, say so in words** next to the number ("No late deliveries"), and only while
  the data is current (§4).

## 3. Comparison and charts

- **Each headline number has one comparison,** or the plan says why it needs none: the previous period, a
  target, a normal range. The KPI header of an analytical card needs a target and its deviation, and its trend
  arrow is optional ([Analytical Card](docs/ui-elements/analytical-card.md)): a number without a target does not
  use that header.
- **Compare like with like.** A period that is not finished is compared with the same elapsed part of the
  earlier one. Against a finished period it is shown as "so far", never as a drop. Projected and reference values
  use SAP's patterns and are never added into an actual total
  ([Chart – Semantic Patterns](docs/foundations/best-practices/ui-elements/charts-vizframe/chart-semantic-pattern.md)).
- **Small bases.** Check whether the business definition permits a percentage and what it means for a small or zero denominator. Confirm the threshold before using it.
- **Chart type** follows the relationship the role must see
  ([Choosing the Correct Chart Type](docs/foundations/best-practices/ui-elements/charts-vizframe/choose-the-correct-chart-type.md))
  and the chart's own page. Use one chart type per kind of relationship on a page.
- **Scale.** Bars and columns are compared by length, so they start at zero. The analytical card offers a scale
  without zero for line, bubble, and scatter charts only. Charts that compare amounts of one unit share the value
  scale; charts of different measures over time share the time axis.
- **A chart is also text.** It has a title that says what it shows, a short text alternative that names the
  chart and says where its data is, and the data as a table or a summary on the page, for everyone
  ([W3C – Complex Images](https://www.w3.org/WAI/tutorials/images/complex/)). A value the role decides from is
  on the screen as text, not only in a popover on hover (`rules.md` §2). An interactive chart works by keyboard,
  and its values are announced with their context ("Monday, 12 late deliveries").

## 4. Freshness and missing data

A number that is old, missing, or zero looks the same unless the page says which it is. First tell the cases
apart in the data. Use the following cases to exercise the data contract. For the visible state and its message channel, follow the selected Fiori component and floorplan.

| Situation | What must hold |
|---|---|
| A known zero | Told apart from a missing value in the data, and displayed the component's way (a worklist tab keeps "(0)", a table title drops its count), in the state its thresholds give it. Zero can be the problem |
| No value: not recorded yet, not applicable, or outside the period | Never shown as zero. Displayed the component's way: an empty state that says why, or a blank cell for a micro chart in a table. No all-clear ("Nothing needs attention") without data |
| The app launches, or the person navigates to the page | Placeholder loading (`patterns-and-states.md` §7). When it fails: the blueprint's error state |
| One block loads later (a tab, the detail of a selected item), or the person asks for a refresh | Busy state on the smallest container after about 1 s |
| An automatic refresh runs | The current values stay: no placeholder, no flash to zero, no busy overlay |
| The filter or the period changed and the numbers that depend on it are loading | Those numbers are marked as not current until the new ones arrive. A value never stands under a filter it does not belong to. Numbers that do not depend on the filter stay (the KPI tags of an analytical list page) |
| A refresh of the same query failed and earlier values exist | Keep them, with one message strip next to the content that is now old (for the page, when everything refreshes together): what failed, the time the data is from, and a way to retry ("Couldn't update. Showing data from 10:42."). A background refresh opens no message box. One card that fails keeps its own message (`blueprints/overview-page.md` §5). The values go and the blueprint's error state shows when the query changed, when the person may no longer see them (a permission error), or when the role must not decide from old values |
| The data is older than its limit | The as-of text takes the critical state and says the age. Flags and "no problems" texts that rest on that data are not shown as current |
| An answer arrives late | A block takes an answer only when it is for the block's current query and comes from its newest request |
| Sample values | Labelled, never added to real ones |

- **As-of text.** A page that refreshes itself, or that people keep open, shows the time its data is from: the
  source's time when it gives one, not the time the page last asked. It is a time in the locale ("Updated
  10:42"), per block where blocks refresh separately. A relative text alone ("2 minutes ago") goes stale with
  the page. When the source gives no time, say when the page last checked ("Checked 10:42") and show no
  all-clear: the age of the data is unknown.
- **A refresh does not move the person.** Focus, scroll position, sorting, an open dialog, and typed text stay.
  A selection stays while its items are still in the set; when one is gone, the component's own fallback applies
  and the actions are checked again.
- **Interval and control.** No shorter than the data changes or the decision needs: short intervals disrupt
  (`blueprints/overview-page.md` §5). The person can pause, stop, or hide automatic updates, or set how often
  they come, unless the updating is essential to the activity (WCAG 2.2.2). Check a manual refresh when the flow provides one.
- **Announce an update once.** SAP's [Invisible Message](docs/ui-elements/invisible-message.md) announces a
  refresh and data that was updated automatically. Send one polite message for an update, naming what changed
  for the task ("5 deliveries late"), not one message for each value. A poll that changed nothing is silent.
  Announce a failed refresh and data that passed its limit as well.

## 5. Check the numbers

Screenshots show a broken layout. They do not show three places agreeing on the same wrong number. In the full
check of Workflow step 7:

1. **Fix the dataset and the clock.** The dataset triggers every problem rule of the plan and holds a zero, a
   missing value, a value just below each threshold, one exactly at it, and one just above, and the longest names. Rules that
   depend on time get a fixed evaluation time and time zone. Work out each expected answer from its definition
   and aggregation, outside the page's code: by hand, or with a script that shares no query or function with it.
2. **Read each place as rendered,** on its own: the KPI tag or card, the chart, the table, the tab counts, and
   every text alternative or popover that repeats a number. The same measure, period, and filter give the same
   value everywhere, each in the format of its display: compare a scaled KPI tag with the expected value scaled
   the same way. Parts add up to a total only where the definition says so, not for averages, rates, or a
   top three. A table's title count is compared with the result set, not with the rows rendered so far.
   When permission changes the result, repeat the check and follow the link with a broader and a narrower
   account. Include a case where an out-of-scope record would change the number.
3. **Walk the question from §1.** For an investigation, choose a period or group with known contributors.
   Follow it to the underlying records and check the records and active filters against that selection. For a
   question answered on the chart itself, check that the expected change or comparison can be read there.
   Where the plan has a problem rule, check the problem path: with the dataset loaded, the most urgent
   problem shows at first glance at 1280px and at 390px in the cue the floorplan supports, and a list that opens
   from a number shows exactly the records it counts.
4. **Check freshness,** where the page refreshes: a failed refresh, a slow one, a late answer after a change of
   filters, and data past its limit. `inspect.mjs --walk` switches the network to offline or slow (`scripts.md`
   §6). The late answer and the old data need a test route or a hook that holds one answer back and moves the
   clock: without one, report those two as unverified.
5. **Look for broken values:** `NaN`, `Infinity`, `-0`, "1 deliveries", a percentage on a base of zero.

Load the dataset with `--setup` or a test route. Tests the project already has count for what they assert. A test
whose expected values were worked out apart from the page's code (a fixture with stated totals) covers step 1 for
the places it reads. A test that two views show the same number is a consistency check for step 2 only: both can
share one wrong filter. Run them, cite them, and do what they leave open yourself, or report it as unverified.
Without a dataset or such tests, report the numbers as unverified: values that agree with each other on sample
data are not yet correct.

## 6. In an audit

Within the scope `audit.md` step 2 sets, go through §2 to §5 for the numbers in that scope. What could not be
rendered, or checked against a fixed dataset or the project's own tests (§5), is unverified. `audit.md` step 4 decides each status, by the rule the
finding breaks and the evidence it has; this file adds no status of its own.

- A WCAG criterion (a chart whose values need a pointer, color alone, automatic updates without control), a rule
  of `rules.md` (a missing loading, empty, or error state; a deciding value only in a tooltip), or a written
  project rule decides the status as it does for any other finding. Check the criterion's conditions and
  exceptions first.
- A point that only this file covers (a definition, a comparison, an as-of text, a threshold) is a Usability
  finding when a reproducible walk shows it: what was loaded, what was read where, and what it showed. Without
  such a walk it is a 🔵 Suggestion.
- For a conflict between SAP and a written constraint, use the [audit categories](audit.md). Record a WCAG 2.2 AA failure against its criterion.
- A number that differs from the fixed dataset is reported with both values in either case. Its effect on the
  task and its place in the fix order come from the walk, not from this file.

Cite the SAP page for a design decision, the data contract for a measure and the fixture for a verification result.

Fiori sources include [Analytical Card](docs/ui-elements/analytical-card.md), [Generic Tag](docs/ui-elements/generic-tag.md),
[Invisible Message](docs/ui-elements/invisible-message.md), [Micro Chart](docs/ui-elements/micro-chart.md),
[Overview Page](docs/page-types/floorplans/overview-page.md),
[Analytical List Page](docs/page-types/floorplans/analytical-list-page.md)
