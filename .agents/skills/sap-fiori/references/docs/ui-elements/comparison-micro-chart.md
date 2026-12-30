# Comparison Micro Chart

The comparison micro chart is a bar chart. It compares entries in a top N list. Depending on the width of the parent container, it can have two different layouts: normal view and wide view.

## Intro

The comparison micro chart is a bar chart. It compares entries in a top N list. Depending on the width of the parent container, it can have two different layouts: normal view and wide view. You can use either the [semantic chart palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md#semantic-palette) or the [qualitative chart palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md#qualitative-palette).

*Image: Comparison micro charts in normal view*

*Image: Comparison micro charts in wide view*

## Usage

The comparison micro chart can be embedded into a [table](../foundations/best-practices/ui-elements/tables/table-overview.md), [list](list-overview.md), [tile](tile.md), or [header](../page-types/page-layouts/dynamic-page-layout.md#dynamic-page-header).

## Responsiveness

The comparison micro chart is fully responsive. The size adjusts dynamically based on the dimensions of the parent container. In addition, there are also four fixed sizes – L, M, S and XS. Each fixed size is a snapshot of the fully responsive micro chart for specific dimensions.

*Image: Comparison micro chart with 3 bars \- Size L*

*Image: Comparison micro chart with 3 bars \- Size M*

*Image: Comparison micro chart with 3 bars \- Size S*

*Image: Comparison micro chart with 3 bars \- Size XS*

You can use the smallest XS size to embed the comparison micro chart in the table cells of the [grid table](grid-table.md), [analytical table](analytical-table-alv.md), or [tree table](tree-table.md) (also in condensed mode). Left-align the comparison micro chart in the table cell.

*Image: Comparison micro chart with 3 bars in XS size in the grid table*

### Maximum and Minimum Sizes

The column micro chart can have the following dimensions:

|  | Width | Height |
|---|---|---|
| Maximum | 320 px | 94 px |
| Minimum | 64 px | 18 px |

In normal view, the labels for the bars are positioned on top of each bar.

If the chart width exceeds 192 px, the chart goes into wide view and the labels for the bars are positioned on both sides of the bar.

If the chart width is 96 px or less, the labels are hidden.

*Image: Comparison micro chart with 3 bars and labels on both sides*

*Image: Comparison micro chart with 3 bars and labels above*

*Image: Comparison micro chart with 3 bars without labels*

## Guidelines

- Use a maximum of 12 bars in a single comparison micro chart.
- We strongly recommended using at least 2 bars in a single chart to visualize a comparison.
- When embedding comparison charts in tables, use the same number of bars for all the charts in a given table column. This makes the data comparable and avoids misleading the user. Use a suitable column header to describe the embedded charts.

Do

*Image: Use comparison charts with the same number of bars in a table column*

Don't

*Image: Do not use comparison charts with different numbers of bars in the same table column*

## Resources

#### Elements and Controls

- [Micro Chart](micro-chart.md) (guidelines)
- [Color Palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md) (guidelines)
- Chart Types (guidelines)
