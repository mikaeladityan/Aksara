# Chart – Value-Based Legend

The value-based legend is used to visually represent value ranges through color shades. It is currently available for the heatmap and treemap.

## Intro

The value-based legend is used to visually represent value ranges through color shades. It is currently available for the heatmap and treemap.

*Image: Value-based legend example on a heatmap*

## Layout and Responsiveness

By default, the value-based legend is positioned to the right of the data plot. If there isn’t enough space (for example, in portrait mode on a smartphone), it moves to the bottom. In this case, it is displayed in a condensed format.

*Image: Responsiveness on a smartphone \- Portrait mode*

## Behavior

The default value-based legend comprises five segments and uses the first hue of the sequential color palette.

*Image: Default value-based legend*

## Customization

### Number of Segments

You can change the number of segments from two to nine. The corresponding value ranges are automatically calculated and assigned to each shade. However, you need to assign the colors to the segments yourself.

### Recommended Colors for the Sequential Palette

*Image: Recommended sequential value-based legend from two to nine items*

|  | Color Name |
|---|---|
| **2 values** | sapUiChartPaletteSequentialHue1Light2 |
|  | sapUiChartPaletteSequentialHue1 |
| **3 values** | sapUiChartPaletteSequentialHue1Light2 |
|  | sapUiChartPaletteSequentialHue1 |
|  | sapUiChartPaletteSequentialHue1Dark2 |
| **4 values** | sapUiChartPaletteSequentialHue1Light2 |
|  | sapUiChartPaletteSequentialHue1Light1 |
|  | sapUiChartPaletteSequentialHue1 |
|  | sapUiChartPaletteSequentialHue1Dark1 |
| **5 values** | sapUiChartPaletteSequentialHue1Light2 |
|  | sapUiChartPaletteSequentialHue1Light1 |
|  | sapUiChartPaletteSequentialHue1 |
|  | sapUiChartPaletteSequentialHue1Dark1 |
|  | sapUiChartPaletteSequentialHue1Dark2 |
| **6 values** | sapUiChartPaletteSequentialHue1Light3 |
|  | sapUiChartPaletteSequentialHue1Light2 |
|  | sapUiChartPaletteSequentialHue1Light1 |
|  | sapUiChartPaletteSequentialHue1 |
|  | sapUiChartPaletteSequentialHue1Dark1 |
|  | sapUiChartPaletteSequentialHue1Dark2 |
| **7 values** | sapUiChartPaletteSequentialHue1Light2 |
|  | sapUiChartPaletteSequentialHue1Light1 |
|  | sapUiChartPaletteSequentialHue1 |
|  | sapUiChartPaletteSequentialHue1Dark1 |
|  | sapUiChartPaletteSequentialHue2Light2 |
|  | sapUiChartPaletteSequentialHue2Light1 |
|  | sapUiChartPaletteSequentialHue2 |
| **8 values** | sapUiChartPaletteSequentialHue1Light2 |
|  | sapUiChartPaletteSequentialHue1Light1 |
|  | sapUiChartPaletteSequentialHue1 |
|  | sapUiChartPaletteSequentialHue1Dark1 |
|  | sapUiChartPaletteSequentialHue2Light2 |
|  | sapUiChartPaletteSequentialHue2Light1 |
|  | sapUiChartPaletteSequentialHue2 |
|  | sapUiChartPaletteSequentialHue2Dark1 |
| **9 values** | sapUiChartPaletteSequentialHue1Light2 |
|  | sapUiChartPaletteSequentialHue1Light1 |
|  | sapUiChartPaletteSequentialHue1 |
|  | sapUiChartPaletteSequentialHue1Dark1 |
|  | sapUiChartPaletteSequentialHue1Dark2 |
|  | sapUiChartPaletteSequentialHue2Light2 |
|  | sapUiChartPaletteSequentialHue2Light1 |
|  | sapUiChartPaletteSequentialHue2 |
|  | sapUiChartPaletteSequentialHue2Dark1 |

*Image: Example of a heatmap with an 5-segment sequential value-based legend*

When you use the sequential color palette, you can also change the recommended hue illustrated above (still based on the SAP Fiori chart color palette). If you do so, follow this example for the choice of shades.

### Recommended Colors for the Semantic Palette

*Image: Recommended semantic value-based legend from two to nine items*

|  | Color Name |
|---|---|
| **2 values** | sapUiChartPaletteSemanticGoodLight2 |
|  | sapUiChartPaletteSemanticGood |
| **3 values** | sapUiChartPaletteSemanticGoodLight2 |
|  | sapUiChartPaletteSemanticGood |
|  | sapUiChartPaletteSemanticGoodDark2 |
| **4 values** | sapUiChartPaletteSemanticGoodLight2 |
|  | sapUiChartPaletteSemanticGood1Light1 |
|  | sapUiChartPaletteSemanticGood |
|  | sapUiChartPaletteSemanticGoodDark1 |
| **5 values** | sapUiChartPaletteSemanticGoodLight2 |
|  | sapUiChartPaletteSemanticGoodLight1 |
|  | sapUiChartPaletteSemanticGood |
|  | sapUiChartPaletteSemanticGoodDark1 |
|  | sapUiChartPaletteSemanticGoodDark2 |
| **6 values** | sapUiChartPaletteSemanticGoodLight3 |
|  | sapUiChartPaletteSemanticGoodLight2 |
|  | sapUiChartPaletteSemanticGoodLight1 |
|  | sapUiChartPaletteSemanticGood |
|  | sapUiChartPaletteSemanticGoodDark1 |
|  | sapUiChartPaletteSemanticGoodDark2 |
| **7 values** | sapUiChartPaletteSemanticGoodLight2 |
|  | sapUiChartPaletteSemanticGoodLight1 |
|  | sapUiChartPaletteSemanticGoodHue1 |
|  | sapUiChartPaletteSemanticGoodDark1 |
|  | sapUiChartPaletteSemanticBadLight2 |
|  | sapUiChartPaletteSemanticBadLight1 |
|  | sapUiChartPaletteSemanticBad |
| **8 values** | sapUiChartPaletteSemanticGoodLight2 |
|  | sapUiChartPaletteSemanticGoodLight1 |
|  | sapUiChartPaletteSemanticGood |
|  | sapUiChartPaletteSemanticGoodDark1 |
|  | sapUiChartPaletteSemanticBadLight2 |
|  | sapUiChartPaletteSemanticBadLight1 |
|  | sapUiChartPaletteSemanticBad |
|  | sapUiChartPaletteSemanticBadDark1 |
| **9 values** | sapUiChartPaletteSemanticGoodLight2 |
|  | sapUiChartPaletteSemanticGoodLight1 |
|  | sapUiChartPaletteSemanticGood |
|  | sapUiChartPaletteSemanticGoodDark1 |
|  | sapUiChartPaletteSemanticGoodDark2 |
|  | sapUiChartPaletteSemanticBadLight2 |
|  | sapUiChartPaletteSemanticBadLight1 |
|  | sapUiChartPaletteSemanticBad |
|  | sapUiChartPaletteSemanticBadDark1 |

*Image: Example of a heatmap with an 5-segment semantic value-based legend*

### Range

Finally, you can manually set the range for each segment. Note that for a given segment number, “segment number \+ 1” values are needed (example: \[0,8,9,10,11,20\] for five segments).

If the overall range being defined is different from the real data range, the “\>” and “\<” signs are displayed in the legend.

## Resources

Want to dive deeper? Follow the links below to find out more about related controls, the SAPUI5 implementation, and the visual design.

#### Elements and Controls

- [Chart](../../../../ui-elements/chart.md) (guidelines)
