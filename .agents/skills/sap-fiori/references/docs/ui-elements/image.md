# Image

Images are a powerful way to capture the user’s attention and to communicate your message.

## Intro

Images are a powerful way to capture the user’s attention and to communicate your message. You can use the image control to integrate images into your apps for dedicated purposes.

## When to Use

### Use the image control if:

- You want to display decorative images. Decorative images serve as a visual eyecatcher and are useful to transport the brand identity. Usually, decorative images are used as hero images, headers, or background images.
- You want to display images to support or enhance the page content (for example, visual representations of an object’s design, functions, or features).
- You want to display images in a gallery.

### Do not use the image control if:

- You want to display an image, initials, or a placeholder for a person. Use the [avatar](avatar.md) instead.
- You want to display standardized images for business-related content (such as products, parts, product and company logos, or ad campaign images). Use the [avatar](avatar.md) instead.
- You want to display icons. Use the [avatar](avatar.md) instead.
- You want to display images with a transparent background. Use the [avatar](avatar.md) instead.
- You want to display a placeholder image. Use the [avatar](avatar.md) instead.
- You want to display pictures in a carousel. Use the [carousel](carousel.md) control instead.

## Behavior and Interaction

Images can be non-interactive or interactive. Most commonly, clicking an image opens a [lightbox](lightbox.md) or new tab/window and displays a larger version of the image. If you plan to open a popover or dialog, ensure that this information is announced by the screen reader beforehand (property: ariaHasPopup).

The control also offers an image map option, where one image can have several click areas. Don’t use this option. It’s a relic of past times and has the potential to cause usability issues.

## Guidelines

### Screen Reader Details

- Provide an alternative text for each image for screen reader users. Use the alternative text to describe the visual content specifically for blind or visually impaired users. Only decorative images don’t require an alternative text. The alternative text can also be helpful for sighted users if the image is not available or cannot be displayed.
- An image can be decorative only. Images are considered as decorative if the same information is also conveyed in another content element and the image content is secondary. In other words, if the image doesn’t provide any additional value, it’s decorative. Decorative images are not announced by screen readers.
- In addition to the alternative text, you can also provide screen reader users with more details about an image (property: ariaDetails). For example, images that display technical or scientific content may require background knowledge to understand the image. In the image details, you can include this background knowledge in in text form. For example, if an image shows the construction of a turbine, and certain formulas are required to understand it, the details would describe the formulas first and then relate them to the displayed image content.

### Image File and Quality

- It is extremely important that you choose the right file format when saving your images. Four image formats are used consistently in browsers – PNG, JPG, GIF, and SVG.
- When choosing the format for your image, always be conscious of the image quality and file size.
- Optimize high-resolution images to avoid unnecessarily large files. Large image files can severely impede page performance.

*Image: Good quality*

*Image: Poor quality*

## Responsiveness

The image size adapts responsively to the screen size.

You can also set a fixed width and/or height for an image.

*Image: Images on size S*

*Image: Images on size M*

*Image: Images on size L*

## Examples

*Image: Image on a small screen*

*Image: Image in a carousel*

## Related Links

#### Elements and Controls

- [Avatar](avatar.md) (guidelines)
- [Carousel](carousel.md) (guidelines)
- [Lightbox](lightbox.md) (guidelines)
