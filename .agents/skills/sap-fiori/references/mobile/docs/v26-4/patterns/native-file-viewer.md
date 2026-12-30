# Native File Viewer

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/native-file-viewer) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/native-file-viewer/usage)

Component: FioriNativeFileViewer

## Intro

The native file viewer is an extension of the attachment control that allows users to view video, audio, and text media, as well as preview file types.

*Intro 1 (image omitted)* <!-- offline: ../../media/native-file-viewer-01-c650bd62.png -->

*Native file viewer in compact (left) and expanded (right) size classes*

## Usage

Use the native file viewer to provide a preview of text, video, audio, and text media, as well as preview file types.

*Usage 2 (image omitted)* <!-- offline: ../../media/native-file-viewer-02-ebef580d.png -->

*Different file viewer variations*

## Anatomy

**A. App Bar**

The native Android app bar allows the user to close the native file viewer.

**B. Native File Viewer**

The file viewer displays a variety of file types such as PDF, ZIP, video, text, and image file types. It allows users to interact and preview the attached file types.

*Anatomy 3 (image omitted)* <!-- offline: ../../media/native-file-viewer-03-653a44e9.png -->

*Anatomy of native file viewer*

## Behavior and Interaction

### Tap

Tapping on the screen hides the navigation bar, which allows the user to view content free of distractions.

*Tap 4 (image omitted)* <!-- offline: ../../media/native-file-viewer-04-26e76316.png -->

*Tap behavior on text PDF viewer*

### Scroll

Scrolling is supported for file types whose content can scroll vertically. When the content of a text or PDF file extends beyond the fold, the user can scroll to preview that file’s contents.

*Scroll 5 (image omitted)* <!-- offline: ../../media/native-file-viewer-05-817334c3.png -->

*Scrolling behavior on PDF file viewer*

### Pinch to Zoom

Pinch to zoom allows users to zoom in and out to further inspect textual or graphical content.

*Pinch to Zoom 6 (image omitted)* <!-- offline: ../../media/native-file-viewer-06-1138ac45.png -->

*Pinch to zoom on text viewer*

### View Password-Protected PDF Files

When a user taps a password-protected PDF file, a dialog appears requesting the password before the file is displayed in the native file viewer.

*View Password-Protected PDF Files 7 (image omitted)* <!-- offline: ../../media/native-file-viewer-07-a4c3d3f3.png -->

*Viewing password-protected PDF files*

## Adaptive Design

### Compact and Expanded Screen Sizes

Depending on screen size, the native file viewer scales proportionately to maintain the content’s aspect ratio. On compact and tablet screen sizes, content is displayed in proportion with the overall device size.

*Compact and Expanded Screen Sizes 8 (image omitted)* <!-- offline: ../../media/native-file-viewer-08-dd01c746.png -->

*Compact and expanded text file viewer*

## Variations

### Text Viewer

The text viewer displays textual file types such as .docx, .rtf, and .txt. Text files are displayed edge-to-edge based on the device width. If content exceeds the fold, text will scroll vertically.

*Text Viewer 9 (image omitted)* <!-- offline: ../../media/native-file-viewer-09-1ae08ed7.png -->

*Text viewer*

### Image Viewer

The image viewer displays image file types such as .svg, .jpg, .jpeg, and .png. Images are displayed edge-to-edge based on the device width. Since image media may have different aspect ratios, the video viewer’s aspect ratio is variable depending on the source video’s format.

*Image Viewer 10 (image omitted)* <!-- offline: ../../media/native-file-viewer-10-6f76c321.png -->

*Image viewer*

### Video Viewer

The video viewer displays video file types such as .mov, .mp4, and .mpeg. Videos are displayed edge-to-edge based on the device width. Since video media may have different aspect ratios, the video viewer’s aspect ratio is variable depending on the source video file’s dimensions. In addition, a media player toolbar is displayed at the bottom of the page.

*Video Viewer 11 (image omitted)* <!-- offline: ../../media/native-file-viewer-11-d80bb3c0.png -->

*Video viewer*

### Audio Viewer

The audio viewer displays audio file types such as .mp3, .wma, and .wav. Since audio files have no dimensions, the file viewer will display an icon within a container. This container will have a locked aspect ratio of 16:9.

*Audio Viewer 12 (image omitted)* <!-- offline: ../../media/native-file-viewer-12-34b29870.png -->

*Audio viewer*

### PDF Viewer

The PDF viewer variant is a subset of the text viewer; however, it displays a PDF file type instead. The PDF content is displayed through white canvases against a gray background that mimics the pages within a document.

*PDF Viewer 13 (image omitted)* <!-- offline: ../../media/native-file-viewer-13-b6db145b.png -->

*PDF viewer*

### ZIP Viewer

The zip variant is a standalone viewer for ZIP files. When the user opens the ZIP file, the ZIP contents are displayed as a list of files and/or subfolders.

*ZIP Viewer 14 (image omitted)* <!-- offline: ../../media/native-file-viewer-14-98153988.png -->

*ZIP viewer*

## Resources

Development: [Native File Viewer](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/native-file-viewer.html)

Related Components/Patterns: [Attachment Form Cell](../components/input-and-selection/attach.md)
