# AI Notice

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/in-app-ai-design/patterns/ai-notice)

## Intro

An AI notice informs users when content is AI-generated, reminding them to double-check its accuracy. It should be displayed whenever users engage in AI-related activities, such as receiving AI recommendations or generating AI-driven content. Providing an AI notice is pivotal for achieving transparency and building trust when incorporating AI into product experiences.

*Intro 1 (image omitted)* <!-- offline: ../../../media/ai-notice-01-0536f953.png -->

*AI notice examples from top to bottom: text input (note form cell), list picker form cell, switch form cell and date time form cell*

## Usage

**Do**

- Use an AI notice to inform the user where content is AI-generated on a page.
- Use an AI notice for components or pages that contain AI-generated content.

**Don't**

- Don’t use an AI notice when text is created without AI involvement.
- Don’t use an AI notice for authenticated user input, legally binding actions, and attachment handling.

**Top tips**

- AI notice is available for all form cells that can contain AI-generated content.
- Use recommended AI service names and stay consistent across the app.
- Use the same verb for the same type of form cells. For example, for text inputs, use “Created with AI”. For list picker form cells, switch form cells, and picker form cells, use “Suggested by AI”.
- Avoid overwhelming users with excessive AI notice usage; balance transparency and user experience.
- Assess the risk posed by inaccurate or misleading AI-generated content in a given context, and consider adding optional text (“Verify before use”) for high-risk use cases that require manual user input, contain destructive or critical information, or trigger irreversible actions. These may also involve or affect individuals or organizations outside the current user.
- For low-risk use cases, provide summaries or recommendations. These would typically involve or affect only the current user.

*Usage 2 (image omitted)* <!-- offline: ../../../media/ai-notice-02-6d5dcc92.png -->

*Usage 3 (image omitted)* <!-- offline: ../../../media/ai-notice-03-4cee3c2f.png -->

## Anatomy

**A. AI Notice**

Positioned below the form cell content and the helper text. If no helper text is present, the AI notice displays in the helper text area.

**B. Verification Text (Optional)**

Recommends user verification in cases of high risk, where inaccurate or misleading AI-generated content may be particularly harmful to the user.

**C. Additional Disclosure (Optional)**

Exposes more information about the AI technology used to generate the content. Depending on the use case, this may lead to a bottom sheet or to a browser page.

*Anatomy 4 (image omitted)* <!-- offline: ../../../media/ai-notice-04-c63cefa5.png -->

*AI notice anatomy*

## Behavior and Interaction

For pages with three or fewer AI-generated fields, use the interactive AI notice underneath each field. Users can tap the hyperlink to learn more about the AI technology, including data usage, privacy, and potential risks.

The content and its container can be defined by the app.

*Behavior and Interaction 5 (image omitted)* <!-- offline: ../../../media/ai-notice-05-eba48867.png -->

*Tapping on additional disclosure opens a bottom sheet*

When there are more than three AI-generated fields on a page, display a non-sticky banner along with non-interactive AI notices. User can tap the “View Details” button on the banner to access more information about the AI features.

*Behavior and Interaction 6 (image omitted)* <!-- offline: ../../../media/ai-notice-06-8ba79606.png -->

*Tapping on “View Details” button opens a bottom sheet*

## Variations

### Interactiveness

Non-interactive AI notices with a banner or interactive AI notices are used to inform users when there are AI-generated fields.

*Interactiveness 7 (image omitted)* <!-- offline: ../../../media/ai-notice-07-07adf411.png -->

*From top to bottom: non-interactive AI notice, interactive AI notice*

### Text Variants

An AI notice displaying “Created with AI” indicates that some or the entire content is AI-generated. The AI content can be triggered through a conversational experience or by a local action embedded in the main screen.

An AI notice displaying “Suggested by AI” indicates that the content is recommended by AI, but the content may be drawn from a data source other than AI.

If a third-party AI service is embedded, reference the AI source by adding a prefix.

| Scope | Text Definition (AI Notice) |
| --- | --- |
| Hosted by SAP | - Created with AI - Suggested by AI |
| Third-Party AI Service | - Created with <…> AI - Suggested by <…> AI |

## Resources

SAP Fiori for iOS: [AI Notice](https://www.sap.com/design-system/fiori-design-ios/in-app-ai-design/patterns/ai-notice)

SAP Fiori for Web: [AI Notice](https://www.sap.com/design-system/fiori-design-web/ui-elements/ai-notice)
