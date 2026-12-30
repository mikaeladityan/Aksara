# AI Buttons

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/in-app-ai-design/components/ai-buttons)

Component: Fioriaibuttons

## Intro

AI buttons allow users to trigger an AI-powered feature available within the user flow. The AI icon lets users know where AI-powered actions are available.

The AI button will extend the button component to enable AI-specific interactions.

*Intro 1 (image omitted)* <!-- offline: ../../../media/ai-buttons-01-e014c29a.png -->

*AI button in a card (left) and page (right)*

## Usage

**Do**

- Adhere to the rules for [SAP Fiori Button](../../components/buttons/button.md).
- Use secondary action buttons by default.
- Only use leading icons.
- Only use the star icon.
- Use primary buttons only for the primary action on the page or panel.
- Ensure button labels are concise and descriptive of the action they perform.
- Provide contextual hints that an AI feature is available when using the icon-only AI button.

**Don't**

- Don’t include “AI” in the button text or labels, such as:

  - Create with AI
  - Enhance with AI
  - Generate with AI
- Don’t add trailing icons.
- Don’t use vague or unclear button labels.
- Don’t use two primary buttons in a button group.
- Don't use an icon-only AI button without providing any contextual hints that an AI feature is available.

*Example of AI buttons that use leading star icons and have concise labels describing the action (image omitted)* <!-- offline: ../../../media/ai-buttons-02-9092025f.png -->

*Example of AI buttons that use leading star icons and have concise labels describing the action*

*Example of AI buttons that have a mix of leading star icon usage and have extensive labels (image omitted)* <!-- offline: ../../../media/ai-buttons-03-791da30f.png -->

*Example of AI buttons that have a mix of leading star icon usage and have extensive labels*

*Usage 4 (image omitted)* <!-- offline: ../../../media/ai-buttons-04-4ad16e31.png -->

*Example of an icon-only AI button that offers contextual hints to make the AI feature easily discoverable*

*Usage 5 (image omitted)* <!-- offline: ../../../media/ai-buttons-05-659b117a.png -->

*Example of an icon-only AI button that lacks contextual hints, making the AI feature harder to discover*

## Anatomy

##### A. Container

The container contains an icon and text. With different background colors defined in SAP Fiori Buttons, it visualizes the type and state of the AI button.

##### B. Icon

The sparkle icon indicates that the action is an AI-powered feature.

##### C. Text

The text field describes the action that is triggered by the AI button.

*AI button anatomy (image omitted)* <!-- offline: ../../../media/ai-buttons-06-e1f13289.png -->

*AI button anatomy*

## Behavior and Interaction

### AI Content Generation

Tapping the “Generate” AI button triggers the content generation process. The example below shows how the AI button could change during the content generation process.

#### Stopping AI Generation Process

During content generation, the button changes its appearance and function. The “Generate” button changes to a “Stop Generating” button, enabling users to stop the process at any time.

#### Resuming AI Generation Process

Once the generation process is completed or stopped by the user, the “Stop Generating” button transitions into a “Revise” button.

*AI button before (left), during (center), and after (right) generating content (image omitted)* <!-- offline: ../../../media/ai-buttons-07-da82a859.png -->

*AI button before (left), during (center), and after (right) generating content*

## Resources

Development: [Buttons](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/button.html#button)

SAP Fiori for iOS: [AI Buttons](https://www.sap.com/design-system/fiori-design-ios/in-app-ai-design/components/ai-buttons)

SAP Fiori for Web: [AI Buttons](https://www.sap.com/design-system/fiori-design-web/ui-elements/ai-button), [Quick Prompts](https://www.sap.com/design-system/fiori-design-web/ui-elements/quick-prompts)

Related Components: [Button](../../components/buttons/button.md)
