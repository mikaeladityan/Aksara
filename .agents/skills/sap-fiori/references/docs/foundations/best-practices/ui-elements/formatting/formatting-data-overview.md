# Formatting Data – Overview

## Intro

SAP Fiori applications are often used in an international context, and therefore need to be designed to adapt to different locales. Consistent rules for data formatting and characteristic data styles make the apps easy to work with, while enabling users to solve seamless workflows with cross-border processes and communication.

## Types

Formatters can be applied to different types of data. SAPUI5 provides formatting capabilities to format dates, time, numbers, and comma-separated lists. It is also important to consider general formatting rules when displaying units of measurement.

### Dates

The SAPUI5 date formatter supports 5 different date formats based on international rules: short, medium, long, full, and relative.

For more information, see [Formatting Dates](formatting-dates.md).

*Image: Examples of date formatting*

### Times

The time formatter supports 3 formats: short, medium, and long. The formatting depends on the locale defined in the browser settings.

For more information, see [Formatting Time](formatting-time.md).

*Image: Examples of time formatting*

### Numbers

The number format depends on the data type (integer, float, currency, or percentage) and the relevant length (short, standard, or long).

For more information, see [Formatting Numbers](formatting-numbers.md).

*Image: Examples of number formatting*

### Comma-Separated Lists

Comma-separated lists are typically used to show a series of values in a single line. The rendering of comma-separated lists depends on the locale.

**Hint:**

SAPUI5 provides a formatter for comma-separated lists.

**Do not** create comma-separated lists using hard-coded commas. The resulting format will be incorrect in some languages.

*Image: Comma-separated lists in different languages*

### Units of Measurement

The formatting for units of measurement depends on the type of unit, the language, and the respective control.

For more information, see [Units of Measurement](units-of-measurement.md).

*Image: Examples of units of measurement*

## Related Links

#### Elements and Controls

- [Formatting Dates](formatting-dates.md) (guidelines)
- [Formatting Time](formatting-time.md) (guidelines)
- [Formatting Numbers](formatting-numbers.md) (guidelines)
- [Units of Measurement](units-of-measurement.md) (guidelines)
