# AI Acknowledgement

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/in-app-ai-design/patterns/ai-acknowledgement)

Component: Fioriaiacknowledgement

## Intro

AI acknowledgment brings essential information and announcements about a present AI service to the users’ attention in a standardized way. Its main goal is to educate users about different aspects of AI-enabled applications, including updates to the service, data collection and privacy practices, as well as potential risks. Doing so establishes a baseline for user expectations and lays the foundation for building trust.

AI acknowledgment is an integral part of the broader landscape of “messaging patterns” that emerge within AI services.

*AI acknowledgment for onboarding (left) and in-app service update (right) (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-01-a70357b1.png -->

*AI acknowledgment for onboarding (left) and in-app service update (right)*

## Usage

### High-Risk Use Cases

AI acknowledgment is recommended when the risks associated with user decisions based off AI-generated results are high and difficult to correct. Some examples of high-risk use cases include:

- Privacy/data collection related information
- Legal or financial advice
- Educational content
- News platforms and fact-checking situations

### Low-Risk Use Cases

AI acknowledgment is optional when the risks associated with user decisions based off AI-generated results are low and easy to fix. In some use cases, patterns such as AI Notice could provide enough visual cue to inform the user of possible AI-created content. Some examples of low-risk use cases include:

- Entertainment
- Recipe / lifestyle suggestions
- Generic communication responses and greetings

**Do**

- Inform the user about a present AI service or function.
- Educate the user on important properties of the AI system.
- Notify the user about recent changes to the AI service.
- Provide users with easy access to revisit AI acknowledgment details.
- Enable users to opt in or opt out of AI functionalities.

**Don't**

- Don’t message the user about failed or successful AI processes using the AI acknowledgment pattern.
- Don’t send marketing or advertisement information about the AI service.
- Don’t use the AI acknowledgment pattern for information unrelated to AI systems.
- Don’t make it difficult for users to access AI acknowledgment details.
- Don’t limit user’s ability to manage their preferences for AI functionalities.

*In-app AI service update dialog to inform users about new AI capabilities, with an option to tap the (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-02-0563f805.png -->

*In-app AI service update dialog to inform users about new AI capabilities, with an option to tap the "Learn More" button for additional details*

*In-app AI service dialog used to market premium AI features where the user cannot learn more details (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-03-20db8ad8.png -->

*In-app AI service dialog used to market premium AI features where the user cannot learn more details*

## Anatomy

### Onboarding

The AI Acknowledgment screen is part of the general onboarding flow for the user. It is an agreement between the user and the app, and brings awareness to the user that AI services are present in the app. The agreement explains the terms and functionality of the AI service that is used in the app, as well as what data, if any, is taken from the user in the process. In the general onboarding flow, the AI Acknowledgment screen replaces the optional consent form screen. After reading through the agreement, the user can then decide to either provide their consent or not. Users may also learn more details about the AI services by tapping on a hyperlink. After tapping on the hyperlink, a bottom sheet is triggered that provides the user with more details on the AI services and how the user’s information is used or stored in the app.

*AI Acknowledgment screen within the general onboarding flow (left), view AI data privacy details (right) (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-04-12448a29.png -->

*AI Acknowledgment screen within the general onboarding flow (left), view AI data privacy details (right)*

### AI Service Update Notification

When there is an update to the AI data service agreement, a dialog pops up on the screen when users enter the app. The user can then tap “Okay” to exit from the dialog. If the user wants to learn more about the AI update, they can tap “Learn more”, which takes them to a full-screen dialog that provides more information on the latest AI service updates. Once the user is done, they can tap the “X” button to exit from the dialog and return to the app.

*Dialog displaying AI service update notification (left), full-screen dialog displaying detailed information regarding AI service update (right) (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-05-ef767794.png -->

*Dialog displaying AI service update notification (left), full-screen dialog displaying detailed information regarding AI service update (right)*

### Re-Accessing from Settings

On the Settings page within their mobile app, users may re-access the AI acknowledgment data privacy terms or agreement that they initially agreed to at any time. To access the agreement, users may tap into the “AI Acknowledgment” tab within the Settings page to view more details about the agreement and decide whether they want to opt out or stay within the agreement.

*Re-accessing AI Acknowledgment through settings page (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-06-62bf1088.png -->

*Re-accessing AI Acknowledgment through settings page*

## Behavior and Interaction

### Learning More About AI Data Privacy Details

If the user wants to explore more details about their AI data privacy, the AI acknowledgement offers flexible options using bottom sheets and dialogs, allowing them to control how much information is shown. With bottom sheets, users can scroll through content at half height or expand to a full bottom sheet by tapping or swiping up on the handle. They can quickly collapse the bottom sheet back to half height if they prefer to view less information at once.

*Animation · Expanding and collapsing the bottom sheet in the AI Acknowledgement (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-07-b22beb6b.gif -->

*Expanding and collapsing the bottom sheet in the AI Acknowledgement*

### Notifying Users About AI Service Updates

Once there is an update to the AI acknowledgement, we recommend adding contextual hints in the settings page to alert the user and encourage them to review it. When the updates have been reviewed, the AI Acknowledgement section reverts to its default styling to align with the other fields in the settings.

*Animation · Navigating from the settings page to the AI Acknowledgement (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-08-78880f91.gif -->

*Navigating from the settings page to the AI Acknowledgement*

### Opt-Out Preferences

Once the user enters the AI Acknowledgement from their settings, they will have the option to opt out of using in-app AI features and data collection. We also recommend offering the user the option to opt back into AI Acknowledgement if they change their mind after opting out.

While the example shows that opting out means that the AI-enabled features within the application will be disabled, the definition is flexible. For example, opting out could mean that the user is still able to use AI features in-app, but there will be no AI data collection from the user.

To ensure transparency and build trust, we recommend displaying how the user can opt out, as well as outlining the impact opting out may have on their overall experience.

*Animation · Explicitly opting out of the AI Acknowledgement by tapping on an “Opt Out” button (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-09-115b6cec.gif -->

*Explicitly opting out of the AI Acknowledgement by tapping on an “Opt Out” button*

## Variations

As the AI acknowledgement pattern is intended as guidance only, there is flexibility to customize the content within the general message, bottom sheets, and dialogs. We recommend adapting the provided examples to suit the specific use case and using clear, straightforward language to maintain transparency and build trust with users.

*AI Acknowledgement bottom sheet variations (image omitted)* <!-- offline: ../../../media/ai-acknowledgement-10-74091b0b.png -->

*AI Acknowledgement bottom sheet variations*

## Resources

Development: [Illustrated Message](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/illustrated_message.html), [MaterialAlertDialogBuilder](https://github.com/material-components/material-components-android/blob/master/docs/components/Dialog.md)

SAP Fiori for iOS: [AI Acknowledgement](https://www.sap.com/internal/fiori-design-ios/article/ai-acknowledgment/)

SAP Fiori for Web: [AI Acknowledgement](https://www.sap.com/design-system/fiori-design-web/ui-elements/ai-acknowledgment)

Related Components: [Illustrated Message](../../components/feedback/illustrated-message.md), [Dialogs](../../components/system-components/dialogs.md)
