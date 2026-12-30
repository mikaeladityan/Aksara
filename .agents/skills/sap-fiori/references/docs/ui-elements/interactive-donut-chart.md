# Interactive Donut Chart

The interactive donut chart is a type of interactive chart used for visual-based filtering in the visual filter bar (VFB) within the analytical list page (ALP).

## Intro

The interactive donut chart is a type of [interactive chart](interactive-chart.md) used for visual-based filtering in the visual filter bar (VFB) within the [analytical list page (ALP)](../page-types/floorplans/analytical-list-page.md).

The interactive donut chart allows the user to filter by parts of a whole – depending on the sorting this would be the biggest or the smallest filter values by measure.

## Usage

### Use the interactive donut chart if:

- You want to give the user the possibility to visually filter data in the [analytical list page](../page-types/floorplans/analytical-list-page.md).
- You want the user to gain insights before filtering large datasets with the visual filter bar.

### Do not use the interactive donut chart if:

- You want to visualize data without using it for filtering.
- You are not using the visual filter bar.
- You want to visualize data for more complex scenarios. In this case, use the [VizFrame chart](chart.md) instead.

## Responsiveness

The interactive chart is fully responsive and supports both [cozy and compact content density](../foundations/visual/cozy-compact.md).

## Layout

The interactive donut chart consists of two mandatory areas – a visualization and an area containing the filter label and measure of the chart. The control itself doesn’t contain an axis title.

*Image: Interactive donut chart \- Layout*

### Filter Labels

The filter labels are left-aligned and may be truncated if not enough space is available.

### Measure and Visualization

The interactive donut chart can display percentage and actual values as a measure but never a mix of both at the same time. Always display measures using one decimal point. Measures should always be visible and never truncated.

The interactive donut chart does not support coloring, and the default color of the bars should not be customized.

Both areas (visualization and filter label/measure) should be aligned and be displayed at the same height.

The visualization is always displayed on the left side, and should not appear in a different position relative to the labels, such as above or below them.

Do

*Image: Do: Align both areas (visualization and filter label and measure) and show them at the same height*

Don't

*Image: Don't: Leave both areas (visualization and filter label and measure) unaligned*

### Values

The interactive donut chart cannot display a mix of positive and negative measure values. It should be used for displaying only positive or only negative values (parts of a whole).

### Semantic Colors

The interactive donut chart supports semantic colors that are shown as color markers. Since interactive charts are used to filter content visually, these markers give users even greater clarity when evaluating the information.

Use semantic colors when you want to make users aware of critical thresholds or categories.

*Image: Example of semantic colors*

## Behavior and Interaction

Selecting and deselecting a section resembles toggle-like behavior. If the user clicks a selected section, it becomes deselected, and vice versa. By default, the interactive donut chart supports multiple selection, allowing the user to select more than one filter value.

*Image: Interactive donut chart \- Interaction*

## Guidelines

Use the interactive donut chart in the visual filter bar if you would like to have a filter for the highest or lowest values of a filter dimension. For example, to filter for the highest or lowest margin, revenue, or cost related to a project.

Within the visual filter bar, only the two biggest or smallest values (depending on the sorting order) are shown, while the rest are aggregated into the “Others” section.

In general:

- Display the measure labels using one decimal point.
- Do not display an axis title.
- Do not display any scrollbars.

## Resources

#### Elements and Controls

- [Interactive Chart](interactive-chart.md) (guidelines)
- [Interactive Bar Chart](interactive-bar-chart.md) (guidelines)
- [Interactive Line Chart](interactive-line-chart.md) (guidelines)
- [Analytical List Page](../page-types/floorplans/analytical-list-page.md) (guidelines)
