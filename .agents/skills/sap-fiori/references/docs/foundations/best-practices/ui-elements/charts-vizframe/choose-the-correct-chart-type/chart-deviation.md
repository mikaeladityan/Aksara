# Chart – Deviation

This article explains how to visualize the deviation (difference or variance) between two measures, such as the difference between the product revenue streams over two years, or the difference between actual expenses and target expenses for different cost centers. The first two sections address deviations within a non-time category. The last two sections are dedicated to time-category. All figures that represent a deviation should include a + or – sign. They can appear in the value axis, close to the data points in the plot area, and in popovers.

## Intro

This article explains how to visualize the deviation (difference or variance) between two measures, such as the difference between the product revenue streams over two years, or the difference between actual expenses and target expenses for different cost centers.

The first two sections address deviations within a non-time category. The last two sections are dedicated to time-category.

All figures that represent a deviation should include a **\+** or **–** sign. They can appear in the value axis, close to the data points in the plot area, and in [popovers](../pop-over.md).

## Deviation Only

This section explains how to visualize the deviation (difference) between two measures, and only the deviation. The chart below shows the difference between the actual cost and budgeted cost for multiple cost centers.

*Image: Bar chart \- Deviation between two measures*

### Deviation in Percentage

It’s a good idea to consider whether the actual value can be given as a percentage when displaying a deviation. The chart below displays the same information as the chart above, but the deviation is expressed in percentage.

*Image: Bar chart \- Deviation in percent between 2 measures*

If the order is not important, you can also rank items to make the values easy to compare, as illustrated below.

*Image: Bar chart \- Ranked deviation in % between 2 measures*

## Deviation and Measures

Sometimes you may want to display two measures and the variance (deviation) between them.

The best way to achieve this is by displaying two charts side-by-side: a [bullet chart](../../../../../ui-elements/bullet-chart.md) to display the two measures, and a bar chart to display the deviation. Placing the variance (deviation) in a separate chart makes it easy to compare the variance.

The chart below displays the variance between actual expenses and planned expenses for different cost centers and the deviation between them.

*Image: Actual and budget values and their deviations*

For the same reason mentioned above, you should consider displaying the deviation in percentages as illustrated below:

*Image: Actual and budget values and their deviations in %*

## Time Deviation Only

This section explains how to show the deviation over time between two measures, and only the deviation. If you want to show the measures as well, please proceed to the the next section called ‘Time Deviation and Measures’.

#### Focus on Value

You can use a [column chart](../../../../../ui-elements/column-chart.md) when the value of the variance is more important than the trend of the variance.

*Image: Deviation over time in a column chart*

### Focus on Trend

Use a [line chart](../../../../../ui-elements/line-chart.md) if you want to focus on the trend of the variation, as illustrated below.

*Image: Trend of a deviation over time using actual values*

Sometimes, it’s better to see the deviation as a percentage. In these circumstances, choose one measure as the reference and express the deviation as a percentage of the reference. The chart below contains the same information as the chart above, but with the variation expressed in percentage. You can now see that the deviation in March and June were very high.

*Image: Trend of the deviation over time given as a percentage*

## Time Deviation and Measures

If you want to display two measures *and* the deviation in the same visualization, you can use two charts one above the other. And, if the trend of the measures *and* the variation is important, or if there are many data points, you can use two line charts as illustrated below.

*Image: Deviation and measures over time \- Deviation in a line*

When the value of the variance is more important than the trend of the variance, you can use a [bullet chart](../../../../../ui-elements/bullet-chart.md) and a [column chart](../../../../../ui-elements/column-chart.md) side by side. The chart below displays actual and target values over time, as well as the deviation for each time period.

*Image: Actual and target values over time \- Deviation in columns*

##

## Resources

#### Elements and Controls

- [Chart](../../../../../ui-elements/chart.md) (guidelines)
- [Line Chart](../../../../../ui-elements/line-chart.md) (guidelines)
- [Bullet Chart](../../../../../ui-elements/bullet-chart.md) (guidelines)
- [Column Chart](../../../../../ui-elements/column-chart.md) (guidelines)
