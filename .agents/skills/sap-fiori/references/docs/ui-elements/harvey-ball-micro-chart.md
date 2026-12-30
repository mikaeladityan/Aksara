# Harvey Ball Micro Chart

You can use a Harvey Ball chart to visualize a value compared to its total.

## Intro

You can use a Harvey Ball chart to visualize a value compared to its total. This is not a pie chart with multiple values or sections, but rather just one value from a total. If you configure thresholds, the [semantic color](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md#semantic-palette) of the value shows a positive, critical, or negative value. You can also use regular chart colors from the [qualitative palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md#qualitative-palette) without a semantic meaning.

*Image: Different Harvey Ball charts*

## Usage

The Harvey Ball micro chart can be embedded into a [table](../foundations/best-practices/ui-elements/tables/table-overview.md), [list](list-overview.md), [tile](tile.md),or [header](../page-types/page-layouts/dynamic-page-layout.md#dynamic-page-header).

## Responsiveness

The Harvey Ball micro chart is fully responsive. The size adjusts dynamically based on the dimensions of the parent container. In addition, there are four fixed sizes: L, M, S and XS. Each fixed size is a snapshot of the fully responsive micro chart for specific dimensions.

*Image: Harvey Ball micro chart \- Size L*

*Image: Harvey Ball micro chart \- Size M*

*Image: Harvey Ball micro chart \- Size S*

*Image: Harvey Ball micro chart \- Size XS*

You can use size XS to embed the Harvey Ball micro chart in the cells of a [grid table](grid-table.md), [analytical table](analytical-table-alv.md), or [tree table](tree-table.md) (also in condensed mode). Left-align the Harvey Ball micro chart in the table cell.

*Image: Harvey Ball micro chart in size XS in a grid table*

### Maximum and Minimum Sizes

The Harvey Ball micro chart can have the following dimensions:

|  | **Width** | **Height** |
|---|---|---|
| Maximum | 320 px | 94 px |
| Minimum | 64 px | 18 px |

If the chart height is less than 56 px, only the slice label is visible.

## Components

### Labels

If the container scales in height, the size of the micro chart adapts to the available vertical space.

- If the container height increases, the size of the micro chart increases (assuming the available width is suffcient).
- If the container height decreases, the size of the micro chart is reduced again.

If the micro chart is smaller than size S, only the chart slice and slice label are visible. If there is not enough space for the label, it is not shown.

*Image: Harvey Ball micro chart \- components*

## Resources

#### Elements and Controls

- Micro Chart (guidelines)
- [Color Palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md) (guidelines)
- [Chart Types](../foundations/best-practices/ui-elements/charts-vizframe/chart-types.md) (guidelines)
