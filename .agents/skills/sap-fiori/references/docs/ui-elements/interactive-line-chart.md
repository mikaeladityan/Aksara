# Interactive Line Chart

The interactive line chart is a type of interactive chart used for visual-based filtering in the visual filter bar (VFB) within the analytical list page (ALP).

## Intro

The interactive line chart is a type of [interactive chart](interactive-chart.md) used for visual-based filtering in the visual filter bar (VFB) within the [analytical list page (ALP)](../page-types/floorplans/analytical-list-page.md).

It allows the user to filter large sets of data by time period. The user can see both the time period and the measure at the same time, where the period is always the horizontal (X) axis of the chart.

## Usage

### Use the interactive line chart if:

- You want to give the user the possibility to visually filter data in the [analytical list page](../page-types/floorplans/analytical-list-page.md).
- You want the user to gain insights before filtering large datasets with the visual filter bar.
- You want to measure trends and changes over time when filtering.

### Do not use the interactive line chart if:

- You want to visualize data without using it for filtering.
- You are not using the visual filter bar.
- You have scenarios that do not depict time periods.
- You want to visualize data for more complex scenarios. In this case, use the [VizFrame chart](chart.md) instead.

## Responsiveness

The interactive chart is fully responsive and supports both [cozy and compact content density](../foundations/visual/cozy-compact.md).

## Layout

The interactive line chart consists of two mandatory areas – a filter label and an area containing the measure and visualization of the chart. The control itself doesn’t contain an axis title.

*Image: Interactive line chart \- Layout*

### Filter Labels

The filter labels contain the filter criteria and are left-aligned. They may be truncated if not enough space is available. To avoid this, we highly recommend using the [short format](../foundations/best-practices/ui-elements/formatting/formatting-time.md) for time-related filter labels. For example:

- Year: 2017
- Half Year: H1, H2
- Months: Jan, Feb, Mar, Apr, May, Jun, Jul, Aug, Sep, Oct, Nov, Dec
- Quarters: Q1, Q2, Q3, Q4
- Week: W1-W52
- Weekdays: Mon, Tue, Wed, Thu, Fri, Sat, Sun
- Days: Jan 1, Jan 2 … Dec 31

### Measure and Visualization

The interactive line chart can display percentage and actual values as a measure, but never a mix of both at the same time. Always display measures using one decimal point. Measures should always be visible and never truncated.

The interactive line chart does not support coloring, and the default color of the bars should not be customized.

Do

*Image: Do: Display measures in either actual or percentage values*

Don't

*Image: Don't: Display a mix of both actual and percentage values*

### Values

The interactive line chart can display positive, negative and mixed (positive and negative) values.

The time axis line serves as the zero line, which can be displayed accordingly to indicate different relations between the positive and negative values.

*Image: Example: Positive and negative values*

### Semantic Colors

The interactive line chart supports semantic colors, which are shown as color dots. Since interactive charts are used to filter content visually, these colors give users even greater clarity when evaluating the information.

Use semantic colors when you want to make users aware of critical thresholds or categories.

*Image: Example: Showing a critical line chart data point using a semantic color*

## Behavior and Interaction

Selecting and deselecting a section resembles toggle-like behavior. If the user clicks on a selected section, it becomes deselected, and vice versa. By default, the interactive line chart supports multiple selection, allowing the user to select more than one filter value.

*Image: Interactive line chart \- Interaction*

## Guidelines

Use the interactive line chart in the visual filter bar if you would like to have a filter for the highest or lowest values of a filter dimension. For example, to filter for the highest or lowest margin, revenue, or cost related to a project.

In the visual filter bar, the interactive line chart only displays the first or last six data points (such as last six days, last six months, and so on).

In general:

- Display the measure labels with one decimal point.
- Do not display an axis title.
- Do not display any scrollbars.

## Resources

#### Elements and Controls

- [Interactive Chart](interactive-chart.md) (guidelines)
- [Interactive Bar Chart](interactive-bar-chart.md) (guidelines)
- [Interactive Donut Chart](interactive-donut-chart.md) (guidelines)
- [Analytical List Page](../page-types/floorplans/analytical-list-page.md) (guidelines)
