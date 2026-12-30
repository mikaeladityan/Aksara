# Radial Micro Chart

The goal of the radial chart is to display a single percentage value.

## Intro

The goal of the radial chart is to display a single percentage value. The chart consists of a colored radial bar with a percentage value inside.

The radial micro chart can be embedded into a [table](../foundations/best-practices/ui-elements/tables/table-overview.md), [list](list-overview.md), [tile](tile.md), or header.

*Image: Different radial charts*

## Usage

### Use the radial micro chart if:

- You want to display a single value in a table.
- You want to show a percentage value; the proportion of the total is always calculated and displayed as a percentage.
- You want to emphasize the visualization; the circular shape is more prominent.
- You want to use colors from the [chart color palettes](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md).

### Do not use the radial micro chart if:

- You want to display a single value in the form of a fillable shape or group of shapes that describe their context. Use the [status indicator](status-indicator.md) instead.
- You want to make it easier to compare better two or more values visually. Use the [progress indicator](progress-indicator.md) instead.
- You want to display custom values and not only percentages. Use the [progress indicator](progress-indicator.md) instead.

## Responsiveness

The radial micro chart is fully responsive. The size adjusts dynamically based on the dimensions of the parent container. In addition, there are four fixed sizes: L, M, S and XS. Each fixed size is a snapshot of the fully responsive micro chart for specific dimensions.

*Image: Radial micro chart \- Size L*

*Image: Radial micro chart \- Size M*

*Image: Radial micro chart \- Size S*

*Image: Radial micro chart \- Size XS*

You can use size XS to embed the radial micro chart in the cells of a [grid table](grid-table.md), [analytical table](analytical-table-alv.md), or [tree table](tree-table.md) (also in condensed mode). Left-align the radial micro chart in the table cell.

*Image: Radial micro chart in size XS in a grid table*

### Maximum and Minimum Sizes

The radial micro chart can have the following dimensions:

|  | **Width** | **Height** |
|---|---|---|
| Maximum | 320 px | 94 px |
| Minimum | 64 px | 18 px |

If the chart height is less than 56 px, only the slice label is visible.

## Components

### Labels

If the micro chart is smaller than size S, the label moves to the right (outside the radial chart). If there is no space to the right of the chart, no label is displayed.

*Image: Radial micro chart \- components*

## Resources

#### Elements and Controls

- [Micro Chart](micro-chart.md) (guidelines)
- [Color Palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md) (guidelines)
- [Choosing the Correct Chart Type](../foundations/best-practices/ui-elements/charts-vizframe/choose-the-correct-chart-type.md) (guidelines)
