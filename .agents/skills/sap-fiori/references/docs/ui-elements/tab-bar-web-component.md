# Tab Bar

The tab bar comprises a series of tabs that each link to a different content area or view.

## Usage

### Intro

The tab bar comprises a series of tabs that each link to a different content area or view. You can use the tab bar to navigate between subpages for an object, as a filter, or to visualize process steps.

*Tab bar*

### When to Use

Do

Use the tab bar:

- To display multiple subpages for a business object on one page.
- To let users switch easily between subpages.
- To visualize clear-cut process steps.
- To offer prominent, one-click visual filters above a set of items.

Don't

Don’t use the tab bar:

- To show only a single tab.

### Anatomy

#### Tab Bar

1. **Main bar:** Contains two types of element:\
   a. **Tab:** The clickable item inside the tab container.\
   b. **Tab separator:** Visual indicator used to separate the tabs.
2. **Overflow menu:** Contains any remaining tabs that can’t be displayed in the available space.
3. **Content area:** Contains the content for the selected tab.

*Image: Anatomy of the tab bar*

#### Tab

1. **Icon:** Icon for the tab.
2. **Text:** Text for the tab.
3. **Additional text:** Supplementary text for a tab, such as a count.
4. **Subtabs:** A tab can contain subtabs. For details, see [Hierarchies](tab-bar-web-component.md#hierarchies).

The visual representation of the tab adapts automatically, depending on the elements it contains.

*Image: Anatomy of a tab*

### Tab Bar Types

You can use different tab bar types, depending on your use case:

- [Text tabs](tab-bar-web-component.md#text-tabs)
- [Icon tabs](tab-bar-web-component.md#icon-tabs)
- [Filter tabs](tab-bar-web-component.md#filter-tabs)
- [Process tabs](tab-bar-web-component.md#process-tabs)
- [Semantic tabs](tab-bar-web-component.md#semantic-tabs)

#### Text Tabs

Text tabs allow longer labels, which are not truncated. They can also display a count after the text to indicate number of items on the tab page.

*Tab bar with text tabs – live example*

#### Icon Tabs

These round tabs can be populated with any icon. Labels are optional. If you decide to use labels, use them for all tabs. You can use additional text as needed.

*Tab bar with icon tabs*

#### Filter Tabs

When used as a filter, the tab bar can contain a tab for displaying all items (optional), in addition to the individual tabs for each filter attribute. We strongly recommend showing the count as an additional text for every tab.

*Tab bar with filter tabs*

#### Process Tabs

You can also use the tab bar to depict a process. In this case, each tab stands for one step.

*Tab bar with process tabs*

#### Semantic Tabs

For all types of tab bar mentioned above, you can apply semantic colors to the tabs. Semantic tabs help attract the user’s attention and offer additional orientation. The semantic color can be positive, critical, or negative.

**Guideline:**

- Only use semantic colors if it is important for users to know that they need to take action (for example, to indicate errors or critical situations requiring action). Otherwise, use the neutral default colors.
- To comply with the 2-senses accessibility principle, display a semantic icon on all semantic tabs. In addition, use a tab text that reflects the semantic meaning.

Examples

Semantic tabs

### Behavior and Interaction

#### Selection

Only one tab can be selected at a time. Selecting a new tab deselects the tab that was displayed previously.

*Tab selection – live example*

#### Hierarchies

The tab bar supports hierarchies, allowing you to group multiple tabs under a main tab. The label of the main tab then serves as the heading for the group. An arrow indicates that a tab has subtabs.

If the **parent tab has its own content**, it is separated into two interactive areas, like a [split button](menu-button.md):

- Clicking the left area (text) displays the content for the parent tab.
- Clicking the right area (arrow) opens a [menu](menu.md) with the subtabs.

*Parent tabs with own content*

If the **parent tab doesn’t have its own content**, it has only one interactive area. Clicking the main tab opens the [menu](menu.md) with the available subtabs.

*Parent tabs without own content*

### Responsive Behavior

#### Overflow

If there isn’t enough space to show all the tabs on the main bar, an overflow menu appears automatically, containing all the remaining tabs.

You can set the overflow mode, depending on your use case:

- **End (default)**: The overflow only appears at the end of the tab bar. Use this mode if the order of the tabs isn’t relevant.
- **Start and End**: The overflow menu can appear dynamically either on one or on both sides of the tab bar. Where the overflow appears depends on which tab is activated. Use this mode if the tabs need to stay in the same order.

You can also replace the buttons for the overflow menus with custom buttons.

*Overflow mode ‘End’*

*Overflow mode ‘Start and End’*

### Related Links

##### Components

- [Button](button.md)
- [Split Button](menu-button.md)
- [Segmented Button](segmented-button.md)
- [Menu](menu.md)

## Style

### Accessing the component in the SAP Web UI Kit

The SAP Web UI Kit represents the visual appearance of the component. Design characteristics such as color, metrics and general states can be directly inspected. All the variants of the component can be turned on and off when used in a design file via the property list on the right side of the canvas.

### Related Links

[Design Language Basics](../foundations/visual/look-feel-and-wording.md)

Check the Visual Foundations section for design language essentials.
