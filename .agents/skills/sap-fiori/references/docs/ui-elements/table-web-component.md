# Table

A table contains a set of data that is structured in rows and columns.

## Usage

### Intro

A table contains a set of data that is structured in rows and columns.

Table cells can contain any kind of data, including interactive controls that allow users to edit the data, navigate, or trigger related actions.

*Table – live example*

### When to Use

Do

Use the table:

- If you need to display tabular data.
- To enable selection of one or more items when details are needed to choose the correct item.
- If rows are independent of each other and no operations are required across columns.
- If you want to have only one implementation for all devices.

Don't

Don’t use the table:

- To display content that doesn’t require tabular data, such as text or images.
- To create a layout.

### Anatomy

#### Table

1. **Column Header**: Contains the title for each column.
2. **Column**: Vertical arrangement of data within the table. A column represents a single type of information that is associated with each row in the table.
3. **Row**: Horizontal arrangement of data within the table. A row represents a line item for an entity with multiple data points, organized in columns.
4. **Cell**: A cell can contain any type of component. Each cell can contain one or more lines of text.

*Image: Anatomy of a table*

#### Group Row

A group row is a visual separator between sets of data in the table. It is used to group related data and make it easier to read and understand.

Each group row contains a heading that describes the data below it. To preserve the intended design, we strongly recommend using text only.

*Image: Table with group rows*

### Types

You can adapt the following table parameters

- [Set “sticky” column headers](table-web-component.md#table-with-sticky-column-header)
- [Selection mode](table-web-component.md#table-selection-mode)
- [Growing behavior](table-web-component.md#growing-behavior)
- [Components per cell](table-web-component.md#cells-with-additional-components)
- [“No data” message for empty tables](table-web-component.md#table-with-no-data)
- [Display of a busy indicator](table-web-component.md#busy-indicator)

#### Table with Sticky Column Header

You can set the column header of the table to remain fixed at the top of the page during vertical scrolling as long as the table component is in the viewport.

#### Table Selection Mode

The table supports different types of selection mode:

- None (default)
- Single selection
- Multiple selection

**Single selection:** Only one row can be selected.

*Table in single selection mode*

**Multiple selection:** Multiple rows can be selected. A checkbox appears at the beginning of each row.

*Table in multiple selection mode*

You can also specify if a visual response is provided upon press when the user clicks on a row or presses **Enter**.

#### Growing Behavior

You can let the table grow – either by adding a scrollbar to the table or by showing a *More* button. By default, the growing capability is switched off.

**Scroll:** More rows are loaded when the user scrolls to the bottom of the table.

**Button**: Shows a *More* button at the bottom of the table. Pressing the button loads more items.

*Growing mode with ‘More’ button*

You can change the text for the growing button.

In addition, you can display a subtext below the button.

*Growing mode with custom button text and subtext*

#### Cells with Additional Components

You can add additional components to a cell. This allows you to provide additional information, include a visual representation, or otherwise increase usability. Only use components that make sense in the context of the table.

*Example: Product and product ID in one cell*

#### Table with No Data

If no data is available in the table, a “No Data” text is displayed by default. App teams can customize the text.

*Table without data*

#### Busy Indicator

If the table is in the process of fetching data, show the busy indicator. The opacity of the table component is then reduced and the busy indicator is displayed on top of the table content.

*Table in a busy state*

### Behavior and Interaction

#### Focus

Clicking a row sets the focus on that row.

*Focus on a table row – live example*

#### Single Selection Mode

Selecting a row in single selection mode highlights the row.

*Table in single selection mode – live example*

#### Multiple Selection Mode

In multiple selection mode, selecting the checkbox for a **row** selects the row and highlights it.

Selecting the checkbox in the **table header** selects all the table rows at once.

*Table in multiple selection mode – live example*

*Table with group rows in multiple selection mode – live example*

#### Sticky Column Header

If the column headers are set to “sticky”, they remain in place when the user scrolls down.

*Table with sticky column headers – live example*

#### Touch Enablement

The behavior for selecting a row from the table on touch devices is similar to the mouse interaction.

The gesture for selecting a row is a **one-finger tap**.

### Responsive Behavior

You can make tables responsive on smaller screens by hiding columns or by moving some content into the first column.

Use of these responsive features is optional. By default, the table just minimizes all visible columns until they are no longer readable.

**If you don’t implement the responsive behavior, ensure that you provide an adaptive solution for smaller screens.**

#### Minimum Width

For each column, you can set the minimum table width that is required for the column to be displayed. In this way, you can determine which columns are shown for different screen sizes. You can also allow the column to “pop in” instead of hiding it (see below).

#### Pop-In Mode

If the table isn’t wide enough to show all columns, you can opt to let the content of the missing columns “pop in” below the content of the first column.

**By default, the pop-in mode is switched off. App teams must activate it explicitly.**

For smaller screens, you can pick which columns remain in the one-column or two-column table. All other data is moved to the space between two rows, known as the “pop-in area”.

In this area, data for the corresponding cell is provided as a label/value pair. The label is defined by the column header, and the value is taken from the corresponding cell. Labels can be displayed next to the value or above the value.

Within the pop-in area, multiple label/value pairs can be displayed in two ways:

- **Inline**: Label/value pairs are listed next to each other.
- **Block**: Label/value pairs are listed one below the other.

Depending on how the table will be used, we recommend using the last column to show right-aligned content.

*Table in pop-in mode*

#### Content Density

The table is available in two different sizes:

- **Cozy:** Broader spacing for touch devices
- **Compact:** Regular spacing for desktop devices

*Table in cozy mode*

*Table in compact mode*

### Globalization and Localization

For right-to-left languages, the table is mirrored. In pop-in mode, the content pops in on the right.

*Table in left-to-right mode*

*Table in right-to-left mode*

### Related Links

##### Components

- [Button](button.md)
- [Checkbox](checkbox-web-component.md)
- [Busy Indicator](busy-indicator-web-component.md)

## Style

### Accessing the component in the SAP Web UI Kit

The SAP Web UI Kit represents the visual appearance of the component. Design characteristics such as color, metrics and general states can be directly inspected. All the variants of the component can be turned on and off when used in a design file via the property list on the right side of the canvas.

### Related Links

[Design Language Basics](../foundations/visual/look-feel-and-wording.md)

Check the Visual Foundations section for design language essentials.
