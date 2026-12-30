# Chart – Correlation

This article explains how to visualize the relationship between two or three sets of numerical values, and how these values relate to each other.Scatter charts and bubble charts are the most frequently used charts to visualize a correlation, although using a line chart or bar chart side-by-side is also an acceptable solution.

## Intro

This article explains how to visualize the relationship between two or three sets of numerical values, and how these values relate to each other.

**Scatter charts** and **bubble charts** are the most frequently used charts to visualize a correlation, although using a **[line chart](../../../../../ui-elements/line-chart.md)** or **bar chart** side-by-side is also an acceptable solution.

## Two Datasets

The scatter plot is the most efficient chart to show the correlation between two sets of numerical values. The chart below illustrates the correlation between age and income.

*Image: Correlation with a scatter plot*

You can also group all the data points in ranges and display one average value per range, as illustrated below.

*Image: Correlation with a line chart*

### Few Items

When you have a small number of items, you can display the datasets in two sets of bars. This allows you to display the item name just once. Both sets of bars should be sorted by the first set or the second set to make the relationship easily visible by comparing the two shapes.

In the chart below, we can easily see that there is a direct correlation between Revenue and Margin, although ‘Servers’ is an outlier.

*Image: Correlation between 2 sets of values in bar chart*

## Three Datasets

You can use a bubble chart to show the correlation between three sets of numerical values. One set can be displayed in the horizontal axis, another set can be displayed in the vertical axis, and the third set can be represented by the size of the bubbles.

It’s difficult to precisely compare the size of bubbles. Therefore, it’s better to only use the Bubble chart when you want people to grasp a rough approximation of the values represented by the size of the bubbles.

The bubble chart below shows how the probability of the sales opportunty relates to the estimated close date and the expected revenue which is represented by the size of the bubble. In this context, the sales opportunity bubble usually begins in the bottom right quadrant, and moves to the top left quadrant of the chart over time.

*Image: Correlation with a bubble chart*

## Resources

#### Elements and Controls

- [Chart](../../../../../ui-elements/chart.md) (guidelines)
- [Line Chart](../../../../../ui-elements/line-chart.md) (guidelines)
