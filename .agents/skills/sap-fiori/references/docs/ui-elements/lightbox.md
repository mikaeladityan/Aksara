# Lightbox

The lightbox control allows the user to view an image in its original size.

## Intro

The lightbox control allows the user to view an image in its original size. This control displays the image in a popup while dimming the rest of the screen.

## Usage

### Use the lightbox if:

- The thumbnail view is not detailed enough, and it would help the user to see the image in its original size.
- The original size of the image is bigger than the thumbnail.

### Do not use the lightbox if:

- The image you are using is smaller than or as big as the thumbnail.
- There is another click event attached to the [image control](image.md).
- You are using an image placeholder to display the object.

## Responsiveness

The lightbox container is displayed in the middle of the screen.

The image is displayed in its original size unless the original image size is bigger than the size of the screen. In this case, the image is resized proportionally in order to be fully visible and fit on the screen.

On a mobile device, flipping the device to landscape mode will flip the lightbox. The image will then be adjusted to fit the new dimensions.

*Image: Lightbox \- Size XL*

*Image: Lightbox \- Size S*

## Components

The lightbox contains the following components:

1. **Lightbox container:** This is the main container that holds all other components.
2. **Image:** This component is an embedded [image control](image.md) that displays the image file with the maximum available size. The size of the image should not exceed the original size and it should fit within the screen.
3. **Image title:** This component is mandatory and is used to describe the object to which the image is attached.
4. **Image subtitle:** This component is optional and is used to give additional information about the object.
5. ***Close* button:** This is a mandatory component and is used to close the lightbox container.

*Image: Components of the lightbox*

## Behavior and Interaction

### Basic Interactions

The lightbox control is attached to the press event of the [image control](image.md). To trigger the lightbox, the user should click an image. Every image with an attached lightbox control is indicated with a zoom icon on the bottom right.

*Image: Lightbox \- Zoom icon*

When the lightbox control is triggered, the lightbox overlays the page content and the rest of the screen is dimmed out.

If it takes more than one second to load the original image, a [busy indicator](busy-indicator.md) is shown inside the lightbox container.

The user can close the lightbox by clicking the *Close* button or by clicking outside of the lightbox container.

*Image: Lightbox \- Image loading*

*Image: Lightbox \- Basic interactions*

### Error Handling

An [illustrated message](illustrated-message.md) is displayed inside the lightbox when:

- The original file is missing or the connection to the server is lost.
- The image takes more than 10 seconds to load due to a server error or the size of the image.

**Hint:**

The URL of the image is mandatory. If it is not specified, the lightbox will not be triggered.

*Image: Lightbox \- Error message*

## Resources

#### Elements and Controls

- [Image](image.md) (guidelines)
- [Illustrated Message](illustrated-message.md) (guidelines)
