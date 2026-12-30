# Chart – Time Axis

The time axis is compatible with a number of charts and is designed to show the variation of values through time. It can display years, quarters, months, weeks, days, hours, minutes, and seconds.

## Intro

The time axis is compatible with a number of charts and is designed to show the variation of values through time. It can display years, quarters, months, weeks, days, hours, minutes, and seconds.

*Image: Time axis applied to a line chart*

The time axis incorporates three valuable features:

1. All the complexity involved with formatting the labels – including localization – is taken care of automatically
2. The time unit labels behave responsively according to the zoom factor. As you can see below, the time unit labels in the top row change as the zoom increases, while the time unit label in the row below is only displayed once to prevent unnecessary repetition.

*Image: Fully zoomed out*

*Image: Medium zoom*

*Image: Fully zoomed in*

3\. For certain chart types, the physical spacing between your data points accurately respects the time scale being displayed, as opposed to just rendering all your data points equidistantly. We can see what a difference this makes by comparing the charts below. The chart to the left uses the categorical axis and the chart to the right uses the time axis. Even though both charts were generated from exactly the same dataset; they tell completely different stories with respect to how the values have increased over time due to the high concentration of early data points.

*Image: Categorical axis (misleading)*

*Image: Time axis (accurate)*

## Compatible Chart Types

A number of SAP Fiori charts can accommodate the time axis, such as the bubble chart, scatter chart, line chart, column chart, and more.

You can find the full list of charts that can accommodate the time axis in the [chart types](chart-types.md) article.

*Image: Bubble chart with time axis*

*Image: Column chart with time axis*

## Customization

### Choosing Which Time Units are Displayed

By default, the time axis displays day, month, year. However, you can display different time units to suit your dataset using one of 18 recommended combinations:

- Second, minute, hour
- Second, minute, hour, day, month
- Second, minute, hour, day, month, year
- Minute, hour
- Minute, hour, day, month
- Minute, hour, day, month, year
- Day, month
- Day, month, quarter
- Day, month, year
- Week, year
- Week
- Month, year
- Month, quarter, year
- Month, quarter
- Month
- Quarter, year
- Quarter
- Year

Any other custom combinations will likely lead to undesirable results.

**Hint:**

*Define which time units are displayed using the **timeAxis.levels** property.*

### Define the Layout of Your Time Unit Labels

By default, your time unit labels will be displayed in one or two rows depending on the zoom factor that is applied to the time axis at any given time. You will notice below that the time unit labels are not repeated in the bottom row so there is no unnecessary repetition of time unit labels.

*Image: Time axis with two rows of time unit labels*

It is technically possible to force the labels so that they are displayed in just one row as illustrated below, although this will only work in a satisfactory way for two time unit combinations: “year, month” and “quarter, year”.

*Image: Time axis with just one row of time unit labels*

If your chart is going to be displayed in a small space, you can choose to display the first date and the last date in your dataset as illustrated below.

*Image: Time axis displaying first date and last date only*

**Hint:**

*Define the number of time unit label rows using the **timeAxis.levelConfig** property.*

*Just display the first date/time and the last date/time using the **timeAxis.label.showFirstLastDateOnly** property.*

### Formatting the Time Units

By default, the date unit labels follow [SAP UI5 medium date formats](../formatting/formatting-dates.md) which localizes the order of the time unit labels e.g. “7 Aug, 2016” (British) or “Aug 7, 2016” (American). However, three combinations will always be displayed in the same order: “year, quarter”, “year, week” and “quarter, week”. This is because these combinations are not supported by CLDR (Common Local Data Repository) localization standards.

You can use any of the other formats available in SAPUI5 such as “August”, “A” and “08”. However, due to the responsive behavior of the time axis, the zoom factor will affect the way that your time units are displayed. Therefore, you must create and register a format for all potential permutations. For example; if you want to display ‘year, month, day’ you need to create and register separate formats for “year, month, day”, “month, day” and “year”.

**Hint:**

*In order to apply standard SAPUI5 formatting to your dates and times, you must use the **ChartFormatter** and include the following lines of code:*

*var formatterInstance = sap.viz.ui5.format.ChartFormatter.getInstance(); sap.viz.ui5.api.env.Format.numericFormatter(formatterInstance).*

*This will apply the SAPUI5 Medium Time Format to your dates and times, for example Aug 7, 2017\.*

*If you do not want to use the MediumTime Format, you need to create a custom format and register it using registerCustomFormatter and then apply it in timeAxis.levelConfig or timeAxis.CombinationConfig.*

### Defining the Initial View

By default, the time axis will render your chart from your first data point, with a scrollbar if necessary. However, you can decide which data points (or a specific time period) is initially displayed.

**Hint:**

*In order to define the initial view, you must:*

- *Set the **window.start** property to a specific date or time, or you can simply set it to **firstDataPoint**.*
- *Set the **window.end** property to a specific date or time, or you can simply set it to **lastDataPoint**.*

### Managing Null or Missing Values in a Line Chart

If there are going to be null or missing values in your dataset, you can connect the available data points, or create a clear break between them.

*Image: Ignore missing values*

*Image: Break missing values*

**Hint:**

*Set the **plotArea.dataPoint.invalidity** property to:*

- ***Ignore**, so it connects the data points that are available.*
- ***Break**, so the line is broken between data points.*

## Resources

#### Elements and Controls

- [Chart](../../../../ui-elements/chart.md) (guidelines)
