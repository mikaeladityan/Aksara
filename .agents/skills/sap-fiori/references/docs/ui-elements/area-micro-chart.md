# Area Micro Chart

An area micro chart is a trend chart. It provides information for actual and target values for a specific time range.

## Intro

An area micro chart is a trend chart. It provides information for actual and target values for a specific time range. These values are visualized as segmented lines and can be compared to threshold areas shown in the background.

The area micro chart can be visualized in normal or wide mode. If no thresholds are defined, the area micro chart shows only the lines on a transparent background. You can also use colored lines from the [qualitative color palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md#qualitative-palette) or apply [semantic colors](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md#semantic-palette).

*Image: Area micro chart*

## Usage

The area micro chart can be embedded into a [table](../foundations/best-practices/ui-elements/tables/table-overview.md), [list](list-overview.md), [tile](tile.md), or header.

### Use the area micro chart if:

- You want to visualize a trend with information about actual and target values for a specific time range.
- You want to visualize and compare actual and target values with threshold values.

### Do not use the area micro chart if:

- You have a scenario that does not require a comparison over time.

## Responsiveness

The area micro chart is fully responsive. The size adjusts dynamically based on the dimensions of the parent container. In addition, there are four fixed sizes: L, M, S, and XS. Each fixed size is a snapshot of the fully responsive micro chart for specific dimensions.

*Image: Area micro chart \- Size L*

*Image: Area micro chart \- Size M*

*Image: Area micro chart \- Size S*

*Image: Area micro chart \- Size XS*

You can use size XS to embed the area micro chart in the cells of a [grid table](grid-table.md), [analytical table](analytical-table-alv.md), or [tree table](tree-table.md) (also in condensed mode). Left-align the area micro chart in the table cell.

*Image: Area micro chart in size XS in a grid table*

### Maximum and Minimum Sizes

The area micro chart can have the following dimensions:

|  | Width | Height |
|---|---|---|
| Maximum | 320 px | 94 px |
| Minimum | 64 px | 18 px |

If the chart height is less than 56 px, the labels are hidden in the normal mode.\
If the chart height is less than 36 px, the labels are hidden in the wide mode.

## Layout

The area micro chart can be visualized in normal or wide mode. When no thresholds are defined, the area micro chart shows only the lines on a transparent background.

*Image: Area micro chart \- Normal mode*

*Image: Area micro chart \- Wide mode*

*Image: Area micro chart without thresholds*

## Components

### Actual and target values

The actual values are displayed as a solid line, the target values as a dotted line.

### Thresholds

The thresholds are displayed as colored areas in the background.

### Labels

You can show labels for the start and end values, the maximum and minimum values, and the beginning and end of the time range.

If the chart contains only start and end value labels and start and end date labels, each takes up half of the chart width. The responsive behavior of the chart hides the labels if there is not enough space to display them (for XS size and smaller or if If the chart height is less than 56 px for normal mode or less than 36 px for wide mode). Ensure that the labels for the values are not truncated. Bear in mind that if one of the paired labels (start or end) is too long, both labels are hidden.

If the chart also has minimum or maximum value labels, each label takes up a third of the chart width. The minimum or maximum value labels are optional. If the minimum or maximum value label gets truncated, both the minimum and maximum value labels are hidden.

In the wide mode, the labels are placed before and after the chart. The same rules apply to hiding the labels: if one of the paired labels does not fit in, they are both hidden.

*Image: Area micro chart \- Components*

## Guidelines

For the wide mode, we strongly recommend that the chart width is greater than or equal to the chart height. Otherwise, use the normal mode.

Do

*Image: Chart width is greater than or equal to the chart height*

Don't

*Image: Chart width is less than the chart height*

## Resources

#### Elements and Controls

- [Micro Chart](micro-chart.md) (guidelines)
- [Color Palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md) (guidelines)
- [Chart Types](../foundations/best-practices/ui-elements/charts-vizframe/chart-types.md) (guidelines)
