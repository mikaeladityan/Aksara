# Switches

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/switches) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/switches/usage)

Component: FioriSwitch

## Intro

The switch control mimics a physical switch that allows users to turn on/off individual settings, such as personalization or display settings. When users change a switch to “on”, they expect an instantaneous action as soon as the switch changes state.

*Switch on mobile (left) and on tablet (right) (image omitted)* <!-- offline: ../../../media/switches-01-45ec5b28.png -->

*Switch on mobile (left) and on tablet (right)*

## Usage

**Do**

- Use switches in a switch form cell only.
- Use switches to control the availability of related UI elements on the current screen.

**Don't**

- Don’t use switches for selecting states other than on and off.
- Don’t use switches without a form cell container.

## Anatomy

##### A. Text Label

The text label describes the object this switch is controlling.

##### B. Helper Text

The helper text provides additional information about the form cell.

##### C. Switch

The switch control is located on the right side of the cell.

##### D. Label

The label indicates the read-only state. The default labels "On" and "Off" can be replaced with different text combinations such as "Included/Not Included" or "Open/Closed".

*Anatomy of switch form cell (image omitted)* <!-- offline: ../../../media/switches-02-f10af02b.png -->

Anatomy of switch form cell default state (top) and read-only state (bottom)

## Behavior and Interaction

### States

##### Enabled State

Each switch form cell is one touch target. To change the state of a switch, the user can tap anywhere within the cell to toggle.

*Enabled switch form cells (image omitted)* <!-- offline: ../../../media/switches-03-a9ee201e.png -->

*Enabled switch form cells*

##### Disabled State

When a switch is disabled, apply 50% opacity to the whole cell. Disabled cells are not interactive.

*Disabled switch form cells (image omitted)* <!-- offline: ../../../media/switches-04-e877b565.png -->

*Disabled switch form cells*

##### Error State

Use an error message only when necessary. For page level feedback, use a [snackbar](../feedback/snackbar.md).

The error message should be concise. We recommend using one line of text for the error message.

By default, there is no error message. When the error message is triggered, insert the message with padding below the label text before the divider line if used. The content under it will be pushed down.

*Switch form cell with error message (image omitted)* <!-- offline: ../../../media/switches-05-610a9948.png -->

*Switch form cell with error message*

##### Read-Only State

In read-only state, the layout stays the same as in other states, except that the M3 switch is replaced with text. Read-only state is only applied to SAP Fiori switch form cells and leaves the M3 switch unchanged.

*Switch form cell with error message (image omitted)* <!-- offline: ../../../media/switches-06-6354f932.png -->

Switch form cell read-only state on (top) and off (bottom)

## Adaptive Design

The full width of switch form cells adapts to different screen sizes.

*Image unavailable in the SAP source (empty image address).*

*Switch form cell on mobile (top) and on tablet (bottom) (image omitted)* <!-- offline: ../../../media/switches-08-041819bf.png -->

*Switch form cell on mobile (top) and on tablet (bottom)*

## Resources

Development: [FioriSwitch](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/switch.html), [SwitchFormCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/switch-formcell.html)

SAP Fiori for iOS: [Switches](https://www.sap.com/design-system/fiori-design-ios/ui-elements/switches)

Material Design: [Switches](https://m3.material.io/components/switch/overview)
