# Micro Chart

Micro charts help you visualize a small number of data points in a small, non-interactive way.

## Intro

Micro charts help you visualize a small number of data points in a small, non-interactive way. They can be embedded in tiles, SAP Smart Business drilldowns, and any SAPUI5 container (such as SAPUI5 tables).

## Usage

### Use the micro chart if:

- You want to provide tracking at a glance.
- You want to display changes in the data in an easy and condensed way.

### Do not use the micro chart if:

- You are looking for interactive analytics. Use the [analytical card](analytical-card.md) instead.
- You want to display extensive data. Use the [vizFrame chart](chart.md) instead.

## Responsiveness

All micro charts are fully responsive. The size of the control adapts automatically to the size of the parent container and does not have a defined width or height.

## Types

The following micro charts are currently available:

[Area Micro Chart](area-micro-chart.md)

[Bullet Micro Chart](bullet-micro-chart.md)

[Column Micro Chart](column-micro-chart.md)

[Comparison Micro Chart](comparison-micro-chart.md)

[Delta Micro Chart](delta-micro-chart.md)

[Harvey Ball Micro Chart](harvey-ball-micro-chart.md)

[Line Micro Chart](line-micro-chart.md)

[Radial Micro Chart](radial-micro-chart.md)

[Stacked Bar Micro Chart](stacked-bar-micro-chart.md)

## Choosing the Correct Chart Type

Charts are used to visually represent the relationships between numeric values. In order to choose the correct chart type, it’s important to define the type of relationship you want to illustrate.

**Ranking**

If you want to rank items from highest to lowest, or vice versa, we recommend using the [comparison (bar) micro chart](comparison-micro-chart.md). For time-based categories, the [column micro chart](column-micro-chart.md) is more appropriate.

*Image: Micro charts for ranking*

**Comparison**

To compare items that don’t have a particular order, you can use the [comparison micro chart](comparison-micro-chart.md) (offering category and value labels for each part) or the [column micro chart](column-micro-chart.md).

Sometimes it can also be useful to show when a certain value reaches or exceeds a reference point (for example, when an actual value is compared to a target or forecast). In such cases, use a [bullet micro chart](bullet-micro-chart.md). Keep in mind that the bullet micro chart shows data points for given points in time. Do not use it to show a time series.

To compare value totals within and across different categories, you can use the [stacked bar micro chart](stacked-bar-micro-chart.md).

*Image: Micro charts for comparison*

**Variation over Time**

By convention, time is represented horizontally from left to right which means it’s best to use the horizontal axis to represent the time in chart visualizations.

To show changes in measures over time, you can use the [line micro chart](line-micro-chart.md), the [column micro chart](column-micro-chart.md), and the [area micro chart](area-micro-chart.md). The exact chart type depends on the type of change you want to visualize.

If you want to emphasize the trend over time, use the [area micro chart](area-micro-chart.md) (which provides information for actual and target values, visualized and compared to threshold areas) or the [line micro chart](line-micro-chart.md). If you want to emphasize the values themselves, use the [column micro chart](column-micro-chart.md).

*Image: Micro charts for variation over time*

**Part to Whole**

You can use several chart types that depict the contribution of individual values to a whole.

The typical chart for visualizing part of a whole is the [Harvey ball micro chart](harvey-ball-micro-chart.md). This is most suitable if you want to display a single value compared to its total. To show a single percentage value, use the [radial micro chart](radial-micro-chart.md).

The [stacked bar micro chart](stacked-bar-micro-chart.md) works best for visualizing different values as part of one whole; its bars are shown next to each other. The [comparison micro chart](comparison-micro-chart.md) is better if you want to compare parts to each other and display category labels and value labels associated with each part.

*Image: Micro charts for part to whole*

**Deviation**

These chart types visualize the difference or variance between two values (or two sets of values).

To show a time-related deviation between sets of values, use the [area micro chart](area-micro-chart.md) (for example, to show the difference between actual expenses and target expenses), or the [line micro chart](line-micro-chart.md).

If you want to emphasize the deviating values, use the [column micro chart](column-micro-chart.md) (suitable for showing variances), or the [comparison micro chart](comparison-micro-chart.md) (offering category and value labels).

The [bullet micro chart](bullet-micro-chart.md) shows the difference between two values (actual and target) or three values (actual, target, and forecast) at a given point in time.

The [delta micro chart](delta-micro-chart.md) helps to visualize a delta value (difference) between two main key figures, which can be time-related or category-based.

*Image: Micro charts for deviation*

**Distribution**

To visualize how values are distributed within a set, we recommend using the [column micro chart](column-micro-chart.md) or the [comparison micro chart](comparison-micro-chart.md) (offering category and value labels). The [stacked bar micro chart](stacked-bar-micro-chart.md) shows the distribution of values as part of a whole.

If you want to emphasize the shape of the distribution over time, use the [line micro chart](line-micro-chart.md).

*Image: Micro charts for distribution*

## Behavior and Interaction

### Clicking (Optional)

The micro charts include one interaction: a click event that can be switched on or off.

### “No data” Text

When data is missing, a white rectangular placeholder with the text “No data” is shown instead of the chart. The size of the placeholder depends on the size of the chart. No labels and tooltips are shown. The “No data” placeholder can be focused, but it’s not possible to attach a click event to it.

*Image: Area micro chart without data*

*Image: Comparison micro chart without data*

*Image: Line micro chart without data*

*Image: Bullet micro chart without data*

*Image: Delta micro chart without data*

*Image: Radial micro chart without data*

*Image: Column micro chart without data*

*Image: Harvey Ball micro chart without data*

*Image: Stacked bar micro chart without data*

## Guidelines

### Truncation

Never truncate numeric labels, as this could be misleading for the user. If there is not enough space for the label, hide it.

### “No data” Text

If the micro chart is placed in the cell of a [table](responsive-table.md) and there is no data for the chart, leave the cell blank (empty).

*Image: Micro charts without data in table cells*

If the chart is used in the micro chart facet of the [object page header](../page-types/floorplans/object-page.md) and data is missing, make sure the footer of the facet is removed as well if it doesn’t add any value for the user.

*Image: Micro charts without data in the object page header*

## Resources

#### Elements and Controls

- [Color Palettes](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md) (guidelines)
- [Choosing the Correct Chart Type](../foundations/best-practices/ui-elements/charts-vizframe/choose-the-correct-chart-type.md) (guidelines)
- [Area Micro Chart](area-micro-chart.md) (guidelines)
- [Bullet Micro Chart](bullet-micro-chart.md) (guidelines)
- [Column Micro Chart](column-micro-chart.md) (guidelines)
- [Comparison Micro Chart](comparison-micro-chart.md) (guidelines)
- [Delta Micro Chart](delta-micro-chart.md) (guidelines)
- [Harvey Ball Micro Chart](harvey-ball-micro-chart.md) (guidelines)
- [Line Micro Chart](line-micro-chart.md) (guidelines)
- [Radial Micro Chart](radial-micro-chart.md) (guidelines)
- [Stacked Bar Micro Chart](stacked-bar-micro-chart.md) (guidelines)
