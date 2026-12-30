# Signature Form Cell

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/signature-form-cell) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/input-and-selection/signature-form-cell/usage)

Component: Fiori: SignatureCaptureFormCell

## Intro

The signature form cell is an entry point for users to launch the [signature capture](signature-capture.md) component.

*Signature form cell on mobile (left) and on tablet (right) (image omitted)* <!-- offline: ../../../media/signature-form-cell-01-3a2eb977.png -->

*Signature form cell on mobile (left) and on tablet (right)*

## Usage

**Do**

Use the signature capture form cell when user consent is required.

**Don't**

Don’t use the signature capture form cell for insignificant or non-essential tasks.

**Top tips**

- Use a concise header to communicate the purpose and importance of the signature requirement.
- Use an asterisk (\*) next to the header to indicate that the signature is required. For broader or less experienced audiences, include a note such as “Fields marked with an asterisk are required” at the top or bottom of the page, and repeat this consistently across the app.

## Anatomy

**A. Header**

The header introduces the signature form cell and may have an asterisk next to it to indicate that the signature is required.

**B. Text Label**

The text label describes what the signature is for.

**C. Helper Text**

The helper text provides additional information about the form cell.

**D. “Add Signature” Button**

The “Add Signature” button launches the dialog for the signature capture when tapped.

*Anatomy of the signature form cell (image omitted)* <!-- offline: ../../../media/signature-form-cell-02-3f866263.png -->

*Anatomy of the signature form cell*

## Behavior and Interaction

The signature icon is the touch target for the form cell. When it is tapped, it navigates users to the [signature capture](signature-capture.md).

*Activating the signature form cell (image omitted)* <!-- offline: ../../../media/signature-form-cell-03-c5c077ae.png -->

*Activating the signature form cell*

## Adaptive Design

The full width of the signature form cell adapts to different screen sizes.

*Signature form cell on mobile (top) and on tablet (bottom) (image omitted)* <!-- offline: ../../../media/signature-form-cell-04-958a21bf.png -->

*Signature form cell on mobile (top) and on tablet (bottom)*

## Resources

Development: [SignatureCaptureFormCell](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/signature-capture-formcell.html)

Related Components/Patterns: [Signature Capture](signature-capture.md), [Button](../buttons/button.md), [Signature Capture Inline](signature-capture-inline.md)
