# Tree

Trees provide a way to display and work with basic hierarchical data.

## Usage

### Intro

Trees provide a way to display and work with basic hierarchical data. They offer a clear representation of structured information and are typically used in the main list for list-detail scenarios, popovers, or dialogs.

*Tree – live example*

### When to Use

Do

Use the tree component:

- To display hierarchically structured items.
- To enable selection of one or more items from a set of hierarchically structured items.

Don't

Don’t use the tree component:

- To display items that are not structured hierarchically. In this case, use the [list](list-web-component.md) component.
- To select one item from a very small number of non-hierarchical items. A [select](select-web-component.md) or [combo box](combo-box-web-component.md) might be more appropriate.
- The hierarchy turns out to have only two levels. In this case, use a [list](list-web-component.md) with group items.

### Anatomy

#### Tree

1. **Header (optional)**: The first item of the tree serves as a header, and contains the title of the tree.
2. **Node**: Item that contains additional items.
3. **Root**: Single topmost node (level 1).
4. **Leaf**: Item that doesn’t contain any other items.
5. **Expand/collapse icon**: An icon for expanding and collapsing the node is provided automatically for each node that has child nodes.
6. **Footer (optional**): The last item of the tree can serve as a footer.

Anatomy of a tree

#### Standard Tree Item

The standard tree item (ui5-tree-item) is the simplest type of tree item. It provides the most common features, such as text, icon, and a checkbox or radio button.

1. **Checkbox / radio button**:

   - In multiple selection mode, a checkbox is displayed.
   - In single selection mode, a radio button is displayed.
2. **Icon (optional)**: You can place an icon at the beginning of an item (before the text).
3. **Text**
4. **Additional text (optional)**: The tree item can have an additional text located on the far right of the row (property: additionalText). You can also apply a semantic value to this text (property: additionalTextState property).
5. **Delete button**

Anatomy of a standard tree item

#### Custom Tree Item

If additional components are needed, use a **custom tree item**. The custom tree item allows you to use any combination of components inside the tree.

We recommend sticking with the intended tree design and only inserting additional components within the given tree structure.

### Types

#### Standard Tree

Use this variant as a starting point.

*Standard tree – live example*

#### Single Selection

One item in the tree can be selected. To select an item, you can click anywhere on the item. For single selection, this is the preferred mode.

Always keep one item selected. The basic single selection mode doesn’t add any visual indication to the tree. If no item is selected, it can’t be differentiated from trees without selection.

*Single selection – live example*

#### Single Selection with Radio Button

One item in the tree can be selected. For this, the tree provides radio buttons on the left or right side of each line item. Use this selection mode only if clicking on the item triggers something else, such as navigation.

Ideally, always keep one item selected, even in the initial state.

*Single selection with radio button – live example*

#### Multiple Selection

Allows selection of one or more items. For this, the tree provides checkboxes on the left side of each line item. Each item is selected independently of the others.

*Multiple selection – live example*

#### Delete

To allow deletion of single items, use the tree in “Delete” mode. This adds a *Delete* button :icon-decline to each item.

Do not use this mode if deleting multiple items at once is the main use case. Delete cannot be used together with single selection or multiple selection.

*Delete – live example*

### Behavior and Interaction

The tree is like a list containing hierarchical data. It acts as a container for items, with the possibility to expand and collapse nodes. In addition, the tree changes the indentation per level dynamically when the user expands a node, based on number of levels currently showing.

See the examples for the following variants:

- [Standard Tree](tree-web-component.md#standard-tree)
- [Single Selection](tree-web-component.md#single-selection)
- [Single Selection with Radio Button](tree-web-component.md#single-selection-with-radio-button)
- [Multiple Selection](tree-web-component.md#multiple-selection)
- [Delete](tree-web-component.md#delete)

### Responsive Behavior

When the width is reduced, item texts can truncate or wrap to ensure that the tree adapts to the new size. For more information, see [Wrapping and Truncation](../foundations/interaction/wrapping-and-truncation.md).

### Related Links

##### Components

- [List](list-web-component.md)
- [Button](button.md)
- [Wrapping and Truncation](../foundations/interaction/wrapping-and-truncation.md)

## Style

### Accessing the component in the SAP Web UI Kit

The SAP Web UI Kit represents the visual appearance of the component. Design characteristics such as color, metrics and general states can be directly inspected. All the variants of the component can be turned on and off when used in a design file via the property list on the right side of the canvas.

### Related Links

[Design Language Basics](../foundations/visual/look-feel-and-wording.md)

Check the Visual Foundations section for design language essentials.
