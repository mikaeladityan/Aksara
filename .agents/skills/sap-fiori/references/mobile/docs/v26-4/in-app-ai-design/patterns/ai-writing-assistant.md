# AI Writing Assistant

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/in-app-ai-design/patterns/ai-writing-assistant)

## Intro

AI writing assistant quickly and seamlessly edits text in text input fields via provided prompts in a panel, allowing users to refine their input and complete writing tasks with efficiency.

*Intro 1 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-01-53968bd8.png -->

*Tapping “Writing Assistant” opens the AI writing assistant panel*

## Usage

**Do**

- Use AI writing assistant for repetitive text writing and editing tasks.
- Use AI writing assistant to spark creativity with diverse outputs.
- Use AI writing assistant to enhance and accelerate text iteration and refinement.

**Don't**

- Don’t use AI writing assistant for non-text editing tasks.
- Don’t use AI writing assistant for customized outputs. Instead, use guided prompts, custom prompts, or Joule.
- Don’t use AI writing assistant where AI-assisted editing adds no value. For example:

  - Pre-populated fields with confident AI recommendations.
  - Unpredictable user intent.
  - Lack of context or data for high-quality results.

**Top tips**

- Use an AI notice when there are AI-generated text fields.
- Prioritize value and performance:
- Use the AI writing assistant on text fields that benefit from creative or iterative suggestions.

  - Coordinate with your product team to limit AI prompts based on user needs and subscription costs.
  - Use a character limit as a parameter for text generation to reduce subscription costs and improve outputs.

## Anatomy

**A. Entry Point**

The “Writing Assistant” button opens the AI writing assistant panel for the selected text input.

**B. Text Input Field**

Allows the user to enter text, with all text updates made by the writing assistant immediately reflected within the input field.

**C. Panel App Bar**

Includes the “Cancel” icon button that allows the user to exit the AI writing assistant without saving any updates.

**D. Writing Assistant Footer**

Includes the “Done” button that allows the user to exit the AI writing assistant and save any updates. Also includes the “Undo” and “Redo” icon buttons that allow the user to navigate through different text versions.

The version annotation updates with every new text edit.

**E. Quick Prompts**

Quick prompts immediately update the text within the text field. Icons are optional but must be consistently used and aligned across apps.

**F. Prompt Groups**

Prompt groups include a list of quick prompts.

**G. Feedback**

Allows the user to provide feedback for every text enhancement.

*Anatomy 2 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-02-ed92b30c.png -->
*Anatomy 3 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-03-030aee07.png -->

*AI writing assistant anatomy*

## Behavior and Interaction

### Opening and Exiting AI Writing Assistant

Tapping the “Writing Assistant” button above the keyboard opens the AI writing assistant panel.

If the user hasn’t yet edited the text using the AI writing assistant, they may immediately close the panel by tapping the “x” button.

*Opening and Exiting AI Writing Assistant 4 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-04-493d20df.png -->

*User opens AI writing assistant and taps quick prompt to update text*

Tapping “Done” saves the latest text content and closes the AI writing assistant. Tapping “Cancel” prompts the user with a confirmation dialog. The user may continue closing the AI writing assistant, losing any text updates, or choose to keep working.

*Opening and Exiting AI Writing Assistant 5 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-05-4a1ab6e2.png -->

*Tapping “Cancel” opens a confirmation dialog*

### Interacting with Elements Outside AI Writing Assistant

The user may scroll behind the AI writing assistant panel. If they tap on another text field or any interactive element behind the panel, they’re prompted by a confirmation dialog.

### Text Editing

Tapping a quick prompt immediately updates the text content inside the input field. While the text is updating, the user can’t interact with the AI writing assistant panel.

Tapping a prompt group pushes to a list of quick prompts.

*Text Editing 6 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-06-dea24763.png -->

*Tapping “Change Tone” pushes to a list of quick prompts*

### Versioning

As the user continues to make edits, the version number updates accordingly. Every quick prompt selection leads to a new version.

*Versioning 7 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-07-16a575c8.png -->

*Tapping quick prompt leads to an updated version*

If the user taps “Undo,” reverts to a previous version, and selects another quick prompt, the updated text will replace any subsequent versions.

*Versioning 8 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-08-926b9616.png -->

*Tapping “Undo” displays “Version 2/3” and tapping quick prompt leads to new “Version 3/3”*

### Feedback

After every text update via quick prompt selection, the user may provide feedback about the output. Tapping the thumbs-up icon submits immediate positive feedback.

*Feedback 9 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-09-0d2c6266.png -->

*Tapping thumbs-up immediately submits positive feedback*

Tapping the thumbs-down icon takes the user to additional feedback options that the user may optionally select before submission.

*Feedback 10 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-10-e8445daf.png -->

*Tapping thumbs-down leads to additional feedback options*

## Variations

### Quick Prompts and Prompt Groups

Quick prompts and prompt groups are customizable. They can also be grouped together as needed in the AI writing assistant panel.

Ensure that accessibility labels and groups are properly considered when customizing the panel layout.

### Text Strings

Use concise and self-explanatory text strings for quick prompts and prompt groups.

A quick prompt text string communicates an immediate action that acts upon the text content.

A prompt group text string represents a category of quick prompts that is displayed upon tapping.

### Iconography

A prompt group is always accompanied by a disclosure icon to indicate that there are additional options upon tapping.

A quick prompt icon is optional and visually represents the quick prompt action. When there isn’t a suitable icon for a quick prompt, omit the icon so as not to confuse the user. Quick prompt icons should be used consistently: either pair all quick prompts with icons or omit icons completely. Additionally, where possible, icon usage should be aligned across all SAP applications.

*Iconography 11 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-11-7c88e074.png -->

*Left to right: example panel, placeholder panel*

*Iconography 12 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-12-a7fadecc.png -->

*Prompt groups always have a disclosure icon*

*Iconography 13 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-13-9d88eb37.png -->

*Pair icons with all quick prompts or omit them completely*

## Terminology

To ensure a consistent user experience, we recommend using the suggested wording.

### Recommended AI UI Text for AI Writing Assistant

| Label for Menu Items | Text for Performed AI Prompt | Description |
| --- | --- | --- |
| Generate | Generated Text | Create first text version |
| Regenerate | Regenerated Text | Regenerate the text using the same prompt |
| Fix Spelling and Grammar | Fixed Spelling and Grammar | Correct errors in spelling and grammar |
| Rewrite Text | \*\* choose performed AI prompt for applied submenu action | Change the structure of the text |
| Adjust Length | \*\* choose performed AI prompt for applied submenu action | Adjust the length of the text |
| Make Bulleted List | Made Bulleted List | Organize information into a list |
| Change Tone | \*\* choose performed AI prompt for applied submenu action | Adjust the style or emotional quality of the text |
| Translate | Translated to < Language # > | Convert text from one language to another |

| Menu Items with Submenu | Labels for Submenu Items | Text for Performed AI Prompt | Description |
| --- | --- | --- | --- |
| Rewrite Text | Simplify | Simplified Text | Make text easier to understand |
|  | Expand | Expanded Text | Elaborate on the content, providing more detail or depth |
|  | Summarize | Summarized Text | Condense information while retaining the key points |
| Change Tone | Make More Casual | Made More Casual | Make text less formal |
|  | Make More Professional | Made More Professional | Make text more formal |
| Adjust Length | Make Shorter | Shortened Text | Reduce the length of the text |
|  | Make Longer | Lengthened Text | Increase the length of the text |
| Translate | Language 1 | Translated to < Language 1 > | Translate text into the selected language |
|  | Language 2 | Translated to < Language 2 > | Translate text into the selected language |

**Information**

For prompts not covered above, apply the following guidelines:

- Use an imperative verb.
- Keep AI action labels as short and clear as possible while prioritizing clarity for users.
- Use the same AI action labels consistently.

## Adaptive Design

AI writing assistant is available on compact and medium/expanded screens, with the bottom sheet having a maximum width of 640dp.

*Adaptive Design 14 (image omitted)* <!-- offline: ../../../media/ai-writing-assistant-14-060f88e7.png -->

*AI writing assistant on expanded screen*

## Resources

SAP Fiori for iOS: [AI Writing Assistant](https://www.sap.com/design-system/fiori-design-ios/in-app-ai-design/patterns/ai-writing-assistant)

SAP Fiori for Web: [AI Writing Assistant](https://www.sap.com/design-system/fiori-design-web/ui-elements/ai-writing-assistant)
