# Smart Chart

The smart chart is a wrapper around existing chart types, and can be used together with all existing chart types within VizFrame.

#### sap.ui.comp.smartchart.SmartChart

**Warning:**

This guideline was written for release 1.52 and is no longer updated. For the latest design guidelines on charts, see [Chart (VizFrame)](chart.md) and [Chart Toolbar](chart-toolbar.md).

**Background:**\
As of guideline release 1.54, the SAP Fiori Design Guidelines contain only general guidelines for all implementations. These guidelines also apply for implementations using smart controls. You can still use the smart chart, but the exact features will no longer be updated in the design guidelines.

## Intro

The smart chart is a wrapper around existing chart types, and can be used together with all existing chart types within VizFrame. The main purpose of the smart chart is to reduce development effort. However, this comes at the expense of decreased flexibility. The smart chart creates visualization based on the underlying OData service and the corresponding annotations. It also adds some generic functionality, such as a [toolbar](table-bar.md), [complex personalization settings](p13n-dialog-popup.md), [variant management](variant-management.md), [breadcrumb](breadcrumb.md), tooltip, drilldown and zoom capabilities. Everything that can be done using the smart chart can also be achieved using the standard [VizFrame Chart](chart.md), but with more development effort.

*Image: Smart chart*

## Usage

### Use the smart chart if:

- Data is fed through OData services.
- You need to reduce development effort.
- You would like to profit from drilldown and detailed information support.

### Do not use the smart chart if:

- You create your own UI coding, and the data is **not** fed through OData services. In this case, use the [VizFrame chart](chart.md) instead.

## Responsiveness

The smart chart is fully responsive It uses the [overflow toolbar control](toolbar-overview.md#overflow-generic), which is a container based on sap.m.Toolbar and which provides overflow when its content does not fit in the visible area. The *Details* text button never moves into the overflow, since it has a central function.

*Image: Size S*

*Image: Size M*

*Image: Size L*

## Layout

The header area contains the title of the smart chart, [variant management](variant-management.md), and the [toolbar](table-bar.md) itself. All of these elements are optional.\
The chart area shows the corresponding chart.

*Image: Schematic visualization of the smart chart*

## Components

1. **Title and/or variant management:** The title provides a short, meaningful summary of the chart content. Use the [variant management](variant-management.md) control only if the user needs to save and load different filter settings and views of the chart.
2. **Breadcrumb:** The interactive [breadcrumb](breadcrumb.md) offers a history of the user’s drilldown path, enabling the user to return to the previous views of the chart.
3. **Details:** If one or more data points are selected, the user can see detailed information for the selection(s) using the *Details* button. In the [popover](popover.md), you can offer both global actions and actions at item level.
4. **Drilldown**: The chart provides two drilldown options:

   - The *Drill Up* / *Drill Down* arrow icon buttons that come by default with the chart.
   - The *Drill Down* button (*recommended*). If no data points are selected, the *Drill Down* button affects all the data in the chart. If one or more data points are selected, drilling down is based on the selection.
5. **Legend**: The *Toggle Legend Visibility* icon button toggles the legend on and off.
6. **Zoom in/out:** The *Zoom In* and *Zoom Out* icon buttons allow users to decrease or increase the number of data points they see in one view.
7. **Download:** The *Download* button downloads the current view of the chart.
8. **Chart personalization:** If you need to let users set the visibility of chart dimensions, or sort and filter data points, you can add a personalization dialog similar to the [P13n dialog](p13n-dialog-popup.md).
9. **Full screen:** The icon button toggles the full screen view.
10. **Chart type switch:** The *Selected Chart Type* icon button offers a [popover](popover.md) with the different available chart types.
11. **Tooltip:** Shows information about the data point on hover.

*Image: Smart chart components*

*Image: Smart chart personalization dialog*

## Behavior and Interaction

### Selection

Data points can be selected by clicking or dragging. Both single selection and multiple selection are possible. Data points, labels, and legend items can be selected. Clicking into the background deselects all data points. For more information, see [Chart – Selection](../foundations/best-practices/ui-elements/charts-vizframe/selection.md).

### Details

The *Details* [popover](popover.md) gives detailed information on each selection made in the chart. The number of selections is shown in brackets.

1. The *Details* popover shows detailed information on the selection.
2. Clicking on an item/selection in the popover shows the semantic navigation ([smart links](smart-link.md)) related to the selection. In the example below, the information is divided into two groups.
3. The third image shows the semantic navigation information for the selected group (*Name*).

## Guidelines

### Semantic Colors

To display chart measures, the smart chart uses semantic coloring based on the UI.DataPoint annotation.

Use semantic coloring when you want to show data points with negative, critical, positive or neutral meanings. Based on the defined threshold values, the color of each data point can be red, green, or orange. For more information on color use, see [Colors](../foundations/visual/colors/morning-horizon.md).

*Image: Smart chart \- Semantic colors*

### Semantic Patterns

The smart chart supports [semantic patterns](../foundations/best-practices/ui-elements/charts-vizframe/chart-semantic-pattern.md), such as dashes, dots, or hatches, in order to distinguish:

- **Actual values**: What values *are* (solid pattern).
- **Projected values**: What values *might* be (dashed line, hatched areas).

## Resources

#### Elements and Controls

- [Toolbar](table-bar.md) (guidelines)
- [Personalization Settings](p13n-dialog-popup.md) (guidelines)
- [Variant Management](variant-management.md) (guidelines)
- [Breadcrumb](breadcrumb.md) (guidelines)
- [VizFrame Charts](chart.md) (guidelines)
