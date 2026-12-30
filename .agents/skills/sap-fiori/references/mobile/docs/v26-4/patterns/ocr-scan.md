# OCR Scan

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/ocr-scan) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/ocr-scan/usage)

Component: Fiori: MlKitTextDetectionView

## Intro

The OCR scan takes advantage of mobile technology to provide users a more efficient way to input data. The scanner identifies specific text from an object or document based on app specific data structure, and pre-fills the form.

*Mobile OCR scan screen (left); tablet OCR scan screen (right) (image omitted)* <!-- offline: ../../media/ocr-scan-01-e0b05dc8.png -->

*Mobile OCR scan screen (left); tablet OCR scan screen (right)*

## Anatomy

The OCR scanner comes as a full-screen modal that includes an app bar, scan window, and alignment guide.

##### A. App Bar

The app bar provides persistent access to two main actions:

- “Close” icon on the left to exit the scanner view
- Flash toggle button on the right to turn the camera’s flash on/off for clearer view of target content.

##### B. Scan Window

The scan window occupies the rest of the screen with a half transparent overlay. Users can see through the overlay to adjust the camera to the right point.

##### C. Alignment Guide

The alignment guide is a frame that assists users to adjust the camera to the right angle and distance. The OCR scanner processes the content inside the alignment guide area. The shape of the frame could be customizable based on the target scanning object, for example, a business card or receipt.

*OCR Scan screen anatomy (image omitted)* <!-- offline: ../../media/ocr-scan-02-dfc3542d.png -->

[https://main--builder-prospect--sapudex.hlx.page/wp-content/uploads/sites/57/2022/01/4.0_OCR_scan_anatomy.png](https://www.sap.com/wp-content/uploads/sites/57/2022/01/4.0_OCR_scan_anatomy.png)

*OCR Scan screen anatomy*

## Behavior and Interaction

### Trigger

OCR scan usually serves as an alternate way to [create](create.md). A common trigger is a menu option to create through scan when users tap on the “Add” or “More” icon in the app bar.

*Launch the OCR scan through the menu (image omitted)* <!-- offline: ../../media/ocr-scan-03-bb9cc95b.png -->

*Launch the OCR scan through the menu*

### Scanning

The scanner launches in a full-screen modal. The camera view is presented in the scan window. Users can adjust the camera position until the target content is inside the alignment guide. Once the content is available, the OCR scanner starts processing the text and pre-fills form fields based on the result.

*Scanning view (image omitted)* <!-- offline: ../../media/ocr-scan-04-c5eb157a.png -->

*Scanning view*

### Confirmation

After the OCR scanner has picked up the text content, it automatically transitions to the create pattern with pre-filled content. Users can compare the pre-populated fields with text on the object and edit the result if needed. There might be additional fields that are not available through scanning. Users can manually complete those fields and finish the create process.

*Information gathered through the OCR Scan are automatically entered (image omitted)* <!-- offline: ../../media/ocr-scan-05-7eb30753.png -->

*Information gathered through the OCR Scan are automatically entered*

## Resources

Development: [MlKitTextDetectionViewOptical Character Recognition (OCR)](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/ocr/ocr.html)

SAP Fiori for iOS: [OCR Scanner](https://www.sap.com/design-system/fiori-design-ios/ui-elements/ocr)
