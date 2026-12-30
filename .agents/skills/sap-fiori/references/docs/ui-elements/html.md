# HTML

The HTML control allows you to display rich text or add freestyle HTML to your apps.

## Intro

The HTML control allows you to display rich text or add freestyle HTML to your apps. This helps to cover use cases that would otherwise not be possible with standard SAP Fiori controls.

**Warning:**

If you opt to use freestyle HTML, **you must make sure that standard capabilities such as theming, accessibility, and responsiveness are supported**.

For more information, see Top Tips below.

## When to Use

**Info:**

Be aware that implementing custom content **costs time and effort for development**.

### Use the HTML control to display:

- (External) HTML content, such as work instructions or articles with images or videos.
- User-created HTML content.
- Content created with the [rich text editor](rich-text-editor.md) (as a live view during creation, or in read-only mode).\
  (While [formatted text](formatted-text.md) only supports a limited set of tags, using HTML will give you the full set of HTML tags.)

### Do not use the HTML control to display:

- In-app help or explanations on how to use your app. Use SAP Companion instead.
- A simple and short text. Use the [text](text.md) control instead.
- A semantically-colored text or a status. Use the [object status](object-display-elements.md) instead.
- An object name with a brief descriptive text. Use the [object identifier](object-display-elements.md) instead.
- A number or total. Use the [object number](object-display-elements.md#object-number) instead.
- A currency. Use the [currency](currency.md) control instead.
- A label. Use the [label](label.md) control instead.
- A single headline. Use the [title](title.md) control instead.

## Components

Where possible, reuse existing controls inside your freestyle content. Do not reinvent standard controls, such as [buttons](button.md) or [popovers](popover.md). Instead, use the the available controls that are described in the SAP Fiori Design Guidelines.

## Behavior and Interaction

When creating freestyle content, always apply the [SAP Fiori design principles](../discover/sap-design-system/vision-and-mission/design-principles.md). Design your interactions on the basis of these principles and build upon existing, established patterns.

If part of your content looks similar to an existing control, it should behave similarly. Do not change established interactions or patterns just because freestyle HTML allows you to, or because it looks more fancy. Users appreciate consistency.

## Responsiveness

Using freestyle HTML comes with responsibilities. Making sure your content is responsive and adaptive is one of them.

If you have a large amount of content, consider an adaptive approach: Don’t try to cram all the content you show on a desktop into a mobile version of your app. Instead, think about how your customers would use this app while away from their PC. For more information, see [Multi-Device Support](../discover/sap-design-system/vision-and-mission/responsiveness-adaptiveness.md).

## Example

The following image showcases how freestyle HTML can be used to create step-by-step work instructions by combining formatted rich text and videos. If you follow the SAP Fiori design guidelines, the freestyle section integrates seamlessly into the SAP Fiori application (shown here as a schematic object page layout).

*Image: Freestyle HTML application example*

## Top Tips

Using freestyle HTML means that you are responsible for taking care of certain aspects that are otherwise covered automatically by standard SAP Fiori controls:

- [SAP Fiori design principles](../discover/sap-design-system/vision-and-mission/design-principles.md)
- [Theming](../foundations/visual/theming.md): Ensure correct theming if the HTML is part of the UI. This is not necessary if the HTML content is entirely user-created.
- Accessibility: For example: contrast ratios, screen reader support, HCB
- [Multi-device support](../discover/sap-design-system/vision-and-mission/responsiveness-adaptiveness.md): Support all screen sizes for both touch- and mouse-enabled devices, including adaptive and responsive behavior.
- **Multi-browser support**: Make sure your custom content is displayed correctly on all prevalent browsers.
- **Performance**: Optimize performance and ensure that your custom content does not slow down the app or the user’s workflow.
- **Translatability**: Make sure that your content is translated correctly.
- **Security**: See the warning below.

**Warning:**

By default, the HTML content (property: content) is not sanitized and is therefore open to XSS attacks. App teams must either sanitize the content themselves, or activate automatic sanitizing with the sanitizeContent property. For more information, see the API reference.

## Related Links

#### Elements and Controls

- [SAP Fiori Design Principles](../discover/sap-design-system/vision-and-mission/design-principles.md) (guideline)
- [Multi-Device Support](../discover/sap-design-system/vision-and-mission/responsiveness-adaptiveness.md) (guideline)
- [Theming](../foundations/visual/theming.md) (guideline)
- Accessibility (guideline)
