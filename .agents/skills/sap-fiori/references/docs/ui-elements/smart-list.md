# Smart List

You can use the smart list control to create lists or trees.

## Intro

You can use the smart list control to create lists or trees.

*Image: Smart list as list*

*Image: Smart list as tree*

**Info:**

Unlike most smart controls, the smart list does not use annotations to create the content automatically.

## When to Use

You can use the smart list if you use an OData service for your app (OData version 2 only).

For detailed recommendations on when to use a list or a tree, see the corresponding guideline articles:

- [When to use a list](list-overview.md#intro)
- [When to use a tree](tree.md#intro)

## Components

The smart list control consists of an [overflow toolbar](toolbar-overview.md) (1) in combination with either the [list control](list-overview.md) (2) or the [tree control](tree.md) (3).

Smart list used as a **list**:

(1) An overflow toolbar on the top\
(2) List control below

*Image: List components*

Smart list used as a **tree**:

(1) An overflow toolbar on the top\
(3) Tree control below

*Image: Tree components*

## Behavior and Interaction

The individual controls mentioned in the *Components* section behave exactly as they would on their own.

For more information, see the respective guidelines:

- [**Overflow Toolbar**: Behavior and Interaction](toolbar-overview.md#behavior-and-interaction)
- [**List Control**: Behavior and Interaction](list-overview.md#behavior-and-interaction)
- [**Tree Control**: Behavior and Interaction](tree.md#behavior-and-interaction-incl-gestures)

## Responsiveness

Both smart list variants are responsive. Each embedded control behaves as specified.

The following schematic examples show how list and tree use cases appear on different devices.

*Image: Responsive list \- Size S*

*Image: Responsive list \- Size M*

*Image: Responsive list \- Size L*

*Image: Responsive tree \- Size S*

*Image: Responsive tree \- Size M*

*Image: Responsive tree \- Size L*

For more information, see the respective guidelines:

- [**Overflow Toolbar**: Responsiveness](toolbar-overview.md#responsiveness)
- [**List Control**: Responsiveness](list-overview.md#responsiveness)
- [**Tree Control**: Responsiveness](tree.md#responsiveness)

## Top Tips

#### List or tree? What you should consider

Due to their one-dimensional layout, lists are much easier for users to grasp than trees. First consider if you can use a list to present your data. Only use a tree if your data requires a hierarchy. Make sure that the nodes are clearly labeled and that information is not nested too deeply.

**Hint:**

The listType property controls whether the smart list presents itself as a list or tree. It must be appended by either List or Tree to work.

#### More guidelines and tips for each component of the smart list

- Guidelines and tips for **[toolbars](toolbar-overview.md#guidelines)**
- Guidelines and tips for **[lists](list-overview.md#guidelines)**
- Guidelines and tips for **[trees](tree.md#guidelines)**

## Related Links

#### Elements and Controls

- [Overflow Toolbar](toolbar-overview.md) (Guideline)
- [List](list-overview.md) (Guideline)
- [Tree](tree.md) (Guideline)
