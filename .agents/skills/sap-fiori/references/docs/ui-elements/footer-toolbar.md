# Footer Toolbar

The footer toolbar always appears as floating footer at the bottom of the screen.

## Intro

The footer toolbar always appears as floating footer at the bottom of the screen. The floating footer property creates some padding between screen and toolbar, improving visibility.

The control is used for closing or finalizing actions that impact the whole page. It is only visible when actions appear, when message handling is visible, or when the draft indicator is displayed. One main advantage of the footer bar is that this bar is always visible and will not scroll away.

Our general guideline is to use only icon buttons **or** text buttons. Icon and text should not be combined into one button. Buttons are always right-aligned.

Buttons are sorted from frequently-used to seldom-used. This ensures that the most important buttons will go into the overflow last.

## Usage

### Use the footer toolbar:

- If you have closing or finalizing actions on your page that apply to the whole page.

### Do not use the footer toolbar:

- If you have different containers on your page (such as charts, tables, and forms) and the action influences only certain items. In this case, place the action as close to the corresponding item(s) as possible.
- If you have global actions (such as *Edit* or *Delete*) that are not finalizing or closing actions. In this case, use the [header toolbar](header-toolbar.md) instead.

## Responsiveness

To enable responsiveness, use the OverflowToolbar control. For more information, please refer to the corresponding section in the [toolbar overview](toolbar-overview.md) article.

The height of the toolbar changes on desktops (compact mode), tablets, and smartphones (cozy mode). For more information about cozy and compact modes, see [content density.](../foundations/visual/cozy-compact.md)

*Image: Footer toolbar \- Size S*

*Image: Footer toolbar \- Size M*

*Image: Footer toolbar \- Size XL*

## Components

The footer toolbar can contain the following components:

- Message indicator
- Draft indicator
- Finalizing/closing actions

*Image: Examples of possible components*

All closing or finalizing actions are placed on the right side of the toolbar.

The footer toolbar can also include a message and draft indicator. For more information, see [draft handling](../foundations/best-practices/global-patterns/object-handling/draft-handling.md) and [messaging](../foundations/best-practices/global-patterns/messaging/messaging.md).

## Behavior and Interaction

Our general guideline is to use only icon buttons **or** text buttons. Icon and text should not be combined into one button. Buttons are always right-aligned.

The buttons are sorted from frequently-used to seldom-used. This ensures that the most important buttons go into the overflow last.

### App-Specific Actions

If needed, you can define your own action for the app. Use text-only [buttons](button.md) with a short, unambiguous text for the action the button performs. A [button text](../foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md) is usually a single-word verb (for example, *Save*). Note that text strings can be longer in other languages.

#### Text vs. Icon Buttons

Use text-only buttons for all finalizing/closing actions (such as *Save*).

## Styles

- Use button styles only if they help the user, and not for decoration.
- Use the emphasized button for primary actions, such as *Save*.
- Use the ghost button style for secondary actions, such as *Return*, and the transparent button for negative path actions, such as *Cancel*.
- Use the semantic button for positive/negative actions (property: type = accept or reject).
- Use only one emphasized button per toolbar and never mix emphasized and semantic buttons.\
  Exception: Additional messaging button for the [message popover](message-popover.md).

For more information, see [Button](button.md) and [Action Placement](../foundations/best-practices/global-patterns/action-placement.md).

## Guidelines

See the [guidelines for the toolbar overview](toolbar-overview.md#guidelines).

## Resources

#### Elements and Controls

- [Menu Button](button.md) (guidelines)
