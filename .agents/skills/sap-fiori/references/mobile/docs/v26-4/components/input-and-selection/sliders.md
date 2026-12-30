# Sliders

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/sliders) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/sliders/usage)

Component: FioriSlider

## Intro

A slider is a control that enables the user to adjust single values within a specified numerical range.

*Sliders on compact (left) and expanded screens (right) (image omitted)* <!-- offline: ../../../media/sliders-01-e4e1ca3c.png -->

*Sliders on compact (left) and expanded screens (right)*

## Anatomy

### Slider Control

**A. Container**

A slider control always stays in a container with reserved paddings to provide enough touch area for users to operate the slider.

**B. Track**

A slider control has a track representing the selectable range. The part of track on the left side of the thumb is selected. The part of track on the right side of the thumb is unselected.

**C. Handle**

The handle indicates the selected value on the track. Users can drag the thumb handle along the track to adjust their selection.

*Anatomy of a slider control (image omitted)* <!-- offline: ../../../media/sliders-02-422f9803.png -->

*Anatomy of a slider control*

### Slider Form Cell

**A. Property Name**

Property name is a label text that identifies the purpose of the slider.

**B. Selected Value**

selected value is a text string that reflects the value being selected.

**C. Slider**

A slider is the control for users to select the value. By default, the minimum value is displayed at the left of the slider control, and maximum value on the right. This minimum and maximum value labels can be changed to icons or other labels that best represent the type of value this slider is controlling.

**D. Helper Text**

Provides additional information about the form cell.

*Anatomy of a slider form cell (image omitted)* <!-- offline: ../../../media/sliders-03-b53550e3.png -->

*Anatomy of a slider form cell*

## Variations

Depending on the use case, different content can be shown/hidden in a slider form cell.

Please choose the format that best serves the use case. Below are some examples.

### Non-Editable Slider Form Cell

When the label text and value text can fit in one row with at least 16dp horizontal padding in between, display them in one line to save vertical screen space.

When the label text and value text can’t fit on the same line, the selected value is moved to the next line.

*Non-editable slider form cell with short label (top) and with long label (bottom) (image omitted)* <!-- offline: ../../../media/sliders-04-070e30f0.png -->

*Non-editable slider form cell with short label (top) and with long label (bottom)*

### Editable Slider Form Cell

This variation allows users to set the slider to an exact value by typing in addition to dragging the slider thumb. The selected value text becomes an input field at the right side of the slider control, replacing the maximum value. This variation is useful when users want to select a specific value. We recommend adding the minimum and maximum values to the slider label so that users know the exact range they can choose from.

*Editable slider form cell (image omitted)* <!-- offline: ../../../media/sliders-05-17c5ad0f.png -->

*Editable slider form cell*

### Slider Form Cell with Icons

In this use case, the actual value of selection is not important for users to see. Therefore, the value text can be removed. This is also an example of using icons instead of minimum and maximum value.

*Slider form cell with icons (image omitted)* <!-- offline: ../../../media/sliders-06-edc01006.png -->

*Slider form cell with icons*

### Grouped Sliders

In general, each slider cell is stand-alone. Group sliders together only when all of them contribute to one attribute, for example, when red, green, and blue define one color. You can use an icon or short to label each row. Text labels should be as concise as possible. Within one group, use the row with the longest label or shortest slider as a reference and vertically align the other rows to it.

*Three grouped slider form cells (image omitted)* <!-- offline: ../../../media/sliders-07-66dd3b2b.png -->

*Three grouped slider form cells*

*Three ungrouped slider form cells controlling different types of volume (image omitted)* <!-- offline: ../../../media/sliders-08-09dab441.png -->

*Three ungrouped slider form cells controlling different types of volume*

## Behavior and Interaction

### States

#### Error State

Use validation messages only if necessary, for example, to show error messages or direct feedback for this control. Do not distract users with unimportant information. For page level feedback, use a [snackbar](../feedback/snackbar.md) instead.

The validation message should be concise. One line of text is recommended for the validation message.

By default, there is no validation message. When the validation message is triggered, insert the message with padding below the 48dp slider control area before the divider line if used. The content under the slider form cell will be pushed down.

*Slider form cell with error message (image omitted)* <!-- offline: ../../../media/sliders-09-f77f8098.png -->

*Slider form cell with error message*

## Adaptive Design

The full width of slider form cells adapts to different screen sizes.

*Slider on compact (top) and expanded screens (bottom) (image omitted)* <!-- offline: ../../../media/sliders-10-8cfc0c54.png -->

*Slider on compact (top) and expanded screens (bottom)*

## Resources

Development: [FioriSlider](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/slider.html), [SliderFormCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/slider-formcell.html)

SAP Fiori for iOS: [Slider Form Cell](https://www.sap.com/design-system/fiori-design-ios/components/input-and-selection/slider)

Material Design: [Sliders](https://material.io/components/sliders)
