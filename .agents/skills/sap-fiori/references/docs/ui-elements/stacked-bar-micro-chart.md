# Stacked Bar Micro Chart

The stacked bar micro chart is designed to be embedded into a list, table, or object page header as a way to represent related values atop one another in order to visualize the single values as part of a whole.

## Intro

The stacked bar micro chart is designed to be embedded into a [list](list-overview.md), [table](../foundations/best-practices/ui-elements/tables/table-overview.md), or [object page header](../page-types/floorplans/object-page.md#dynamic-page-header-mandatory) as a way to represent related values atop one another in order to visualize the single values as part of a whole. These values can be displayed in two different ways:

#### Percentage compared to 100%

- Use percentage values if your goal is to see each value in the composition as a percentage of the whole. In this case, the sum of the bars is always 100%.

*Image: Percentage values (without labels)*

#### Values compared to a maximum value

- Use this option in a [list](list-overview.md) or [table](../foundations/best-practices/ui-elements/tables/table-overview.md) if your goal is to compare the sum of the values to a maximum value (for example, the maximum of all data shown in the list or table), whilst still displaying the relative value of each to its local maximum.

*Image: Absolute values (without labels)*

Please note: The stacked bar micro chart does not support negative values.

## Usage

### Use the stacked bar micro chart if:

- You want to visualize a part-to-whole relationship embedded in a list or [table](../foundations/best-practices/ui-elements/tables/table-overview.md), with all the features described above.

*Image: Chart embedded in a table \- Percentage values (without labels)*

*Image: Chart embedded in a table \- Absolute values (without labels)*

- You want to visualize a part-to-whole relationship in an object page header, with all the features described above.

Also consider using a [Harvey Ball micro chart](harvey-ball-micro-chart.md) as an alternative visualization for a part-to-whole relationship.

*Image: Chart embedded in an object header \- Percentage values (with labels)*

*Image: Chart embedded in an object header \- Absolute values (with labels)*

### Do not use the stacked bar micro chart if:

- You want to visualize a part-to-whole relationship on a SAP Fiori tile. The stacked bar micro chart is not designed to be embedded into an SAP Fiori [tile](tile.md) and is therefore not supported. Consider using a [Harvey Ball micro chart](harvey-ball-micro-chart.md) instead.

## Responsiveness

The stacked bar micro chart is fully responsive. The size adjusts dynamically based on the dimensions of the parent container. In addition, there are also four fixed sizes – L, M, S and XS. Each fixed size is a snapshot of the fully responsive micro chart for specific dimensions.

*Image: Stacked bar micro chart \- Size L*

*Image: Stacked bar micro chart \- Size M*

*Image: Stacked bar micro chart \- Size S*

*Image: Stacked bar micro chart \- Size XS*

You can use the smallest XS size to embed the stacked bar micro chart in the table cells of the [grid table](grid-table.md), [analytical table](analytical-table-alv.md), or [tree table](tree-table.md) (also in condensed mode). Left-align the stacked bar micro chart in the table cell.

*Image: Stacked bar micro chart in XS size in the grid table*

### Maximum and Minimum Sizes

The stacked bar micro chart can have the following dimensions:

|  | **Width** | **Height** |
|---|---|---|
| Maximum | 320 px | 94 px |
| Minimum | 64 px | 18 px |

If the label is too long to fit inside the bar, it is hidden. With the minimum chart height, the labels are not shown.

## Components

### Maximum Value

The chart is scaled relative to the maximum value. This means if a maximum value (*maxValue)* is set, then the width of the stacked chart represents the maximum value and each value within the chart is scaled relative to this maximum.

If the maximum value is not set, then the width of the chart represents 100% and each value is displayed as a relative percentage.

### Precision

By setting a specific value for the precision, an application developer can influence rounding calculations by defining how many digits are displayed. By default this value is 1\.

### Display Value

By default, the control displays percentage values on the bars. However, application developers can also set a display property to show absolute values, or to show only bars (by entering a blank space).

### Color

An application developer can set any color for the chart either by using names of [semantic colors](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md#semantic-palette), or by using names from the [qualitative palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md#qualitative-palette) (sapUiChartPaletteQualitativeHue1…11).

**Please note**: A legend is currently not available for the stacked bar micro chart. Since the use of multiple colors is not self-explanatory, we highly recommend using semantic colors and an explanatory title for the chart.

## Resources

#### Elements and Controls

- [Micro Chart](micro-chart.md) (guidelines)
- [Color Palette](../foundations/best-practices/ui-elements/charts-vizframe/color-palettes.md) (guidelines)
- [Choosing the Correct Chart Type](../foundations/best-practices/ui-elements/charts-vizframe/choose-the-correct-chart-type.md) (guidelines)
