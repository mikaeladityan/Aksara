# Illustrated Message

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/feedback/illustrated-message) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/feedback/illustrated-message/usage)

Component: FioriIllustratedMessage

## Intro

An illustrated message communicates empty, error, and success states through a combination of solution-oriented messages, engaging illustrations, and a conversational tone. It turns a situation, even a negative one, into a better experience for users, while ensuring consistency.

*Intro 1 (image omitted)* <!-- offline: ../../../media/illustrated-message-01-c0facf5c.png -->

*Illustrated messages (from left to right): general empty, error, and success state*

## Usage

Use the illustrated message when you want to improve the user experience for one or more message states in your application.

#### Top Tips

##### Turn a negative event into a positive one

Provide a concise, solution-oriented message and use appropriate illustrations.

Ideally, a negative event in a software product doesn’t generate negative emotions. A well-designed illustrated message that leaves users feeling understood and valued can result in a neutral or even positive feeling. Users benefit from thoughtfully crafted illustrated messages every time they encounter them.

*Turn a negative event into a positive one 2 (image omitted)* <!-- offline: ../../../media/illustrated-message-02-9e72e3d1.png -->

*Illustrated message that has positive messaging and cohesive imagery*

*Turn a negative event into a positive one 3 (image omitted)* <!-- offline: ../../../media/illustrated-message-03-93250795.png -->

*Illustrated message that has a problem-oriented message and displays an icon rather than an illustration*

##### Write a coherent, solution-oriented message

Make sure that the illustration, message, and call to action work together as one to clarify the situation. Always provide a message. Never use an illustration without a message. A message combined with an illustration is more powerful than a message alone.

*Write a coherent, solution-oriented message 4 (image omitted)* <!-- offline: ../../../media/illustrated-message-04-e181fac2.png -->

*Illustrated message that has solution-oriented messaging with a related illustration and call to action*

*Write a coherent, solution-oriented message 5 (image omitted)* <!-- offline: ../../../media/illustrated-message-05-f5906144.png -->

*Illustrated message without the message and an illustration unrelated to the call to action*

##### Tailor your message to your use case

Ensure that the default text fits in the context. If not, replace it or make it more precise.

**Example:**
Default text: *No results found / Try changing your search criteria.* Adapted text (supplier table used with a filter bar): *No suppliers found / Try adjusting your filter settings.*

We recommend replacing generic terms such as “data” and “object” with your specific business object.

**Example:**
Default text: *There’s no data yet / When there is, you’ll see it here.* Adapted text: *There are no orders yet / When there are, you’ll see them here.*

*Tailor your message to your use case 6 (image omitted)* <!-- offline: ../../../media/illustrated-message-06-fc39d891.png -->

*Illustrated message that has enhanced the message to utilize use case-specific terms*

*Tailor your message to your use case 7 (image omitted)* <!-- offline: ../../../media/illustrated-message-07-67f791af.png -->

*Illustrated message displaying a general message without contextual information*

##### Use the illustrated message to communicate high-priority information

Place the illustrated message in dialogs, cards, and at a page level rather than a snackbar or a banner to indicate high-priority empty, error, and success states.

*Use the illustrated message to communicate high-priority information 8 (image omitted)* <!-- offline: ../../../media/illustrated-message-08-1da93cff.png -->

*Illustrated message placed in a full-screen page*

*Use the illustrated message to communicate high-priority information 9 (image omitted)* <!-- offline: ../../../media/illustrated-message-09-de7e3ca8.png -->

*Illustrated message placed in a banner*

##### Prioritize the message over the illustration

When the illustrated message is placed in a container that does not fit all the elements, we recommend removing the illustration so that the user can read the entire message.

*Prioritize the message over the illustration 10 (image omitted)* <!-- offline: ../../../media/illustrated-message-10-c222d81e.png -->

*Illustrated message that prioritizes the content over the illustration so the most important information can fit in the container*

*Prioritize the message over the illustration 11 (image omitted)* <!-- offline: ../../../media/illustrated-message-11-d61a8866.png -->

*Illustrated message including all elements that do not fit within the container’s available space*

## Anatomy

**A. Illustration (Optional)**

The illustration is used to help clarify the situation and add personality. The illustration should be appropriate for the use case and the container being used, such as a dialog or card.

This section can display an illustration from an app-specific library, or one provided by the core design team’s illustration library.

**B. Title**

The title explains the reason for the specific state in simple words, preferably in a single line, using sentence case.

If you are using one of the standard use cases, you can refine the default text and customize it to the precise use case.

**C. Description (Optional)**

The description can be used to add details and prompt the user what to do next, preferably in two sentences or less. Like the title, the description’s default text can also be customized to fit a specific use case.

**D. Call to Action (Optional)**

If there are clear next steps for the user to take, there are a maximum of two call-to-action buttons that can be used.

*Anatomy 12 (image omitted)* <!-- offline: ../../../media/illustrated-message-12-448d836a.png -->

*Illustrated message anatomy*

## Adaptive Design

### Illustration Sizes

We recommended using the following fixed mobile illustration sizes for the following containers:

**A. Size XL (320×240)**

Full-screen page, full-screen dialog

**B. Size L (160×160)**

Page section, larger dialogs, large cards (2×3, 2×2)

**C. Size M (92×92)**

Page section, smaller dialogs, medium card (2×1)

**D. Size S (64×64)**

Smaller dialogs, small card (1×1)

**E. Size XS (48×48)**

Smaller dialogs, small card (1×1)

*Illustration Sizes 13 (image omitted)* <!-- offline: ../../../media/illustrated-message-13-ab190822.png -->

*Illustration set with all five illustration sizes*

### Message Width Adaptiveness

Depending on the container in which the illustrated message is placed, the message content can stretch to fill the maximum width of the container. Alternatively, the message container can be set to a fixed width to maintain cohesiveness between a set of illustrated messages.

*Message Width Adaptiveness 14 (image omitted)* <!-- offline: ../../../media/illustrated-message-14-76e363ca.png -->

*Illustrated message description with a fixed width (left) and a description that stretches to fill the available space (right)*

### Call-to-Action Adaptiveness

The call-to-action buttons can fill the whole container or can be aligned left, right, center, or fill the available container space. When using two actions in the illustrated message, the buttons can be stacked in a vertical layout or be placed next to each other in a horizontal layout. If the buttons in a horizontal layout exceed the container’s maximum width, the container will responsively take on a vertical layout to provide ample space for the actions.

*Call-to-Action Adaptiveness 15 (image omitted)* <!-- offline: ../../../media/illustrated-message-15-3a5be26c.png -->

*Illustrated message example that shows buttons in a horizontal call-to-action layout exceeding the container width (left) and adapting to a vertical call to action layout (right)*

## Variations

### Empty State

An empty state is a moment in the user experience when there is no content to display. Some common use cases include:

- Empty list, table, or inbox
- No notifications or planned activities
- Before search

*Empty State 16 (image omitted)* <!-- offline: ../../../media/illustrated-message-16-ae7fe0ce.png -->

*“No task” empty state example*

### Error State

An error state is caused by missing permissions, incorrect configuration, or a system issue. Some common use cases include:

- Unable to load, upload, or connect
- No search results found

*Error State 17 (image omitted)* <!-- offline: ../../../media/illustrated-message-17-f28cc724.png -->

*“Unable to load” error state example*

### Success State

A success state is when an action has been performed without errors or warnings, meaning that the user has achieved a certain task or milestone. Some common use cases include:

- Reaching a daily goal or target
- Completing a work task

*Success State 18 (image omitted)* <!-- offline: ../../../media/illustrated-message-18-5743a35d.png -->

*“Task complete” success state example*

### Custom States

The illustrated message component was designed to be flexible enough to handle custom use cases. Along with altering the actual text content (title, description, or call-to-action label), you can also use your own custom illustrations if they conform to the preset dimensions of the different available illustration/image sizes mentioned in the above adaptive design section.

*Custom States 19 (image omitted)* <!-- offline: ../../../media/illustrated-message-19-5a83e67e.png -->

*Illustrated message with custom text content and illustration that aligns with the set mobile illustration sizes*

### Message Text Variations

The illustrated message title has a default font size of (Subtitle 2) and a larger title variation of 20pt font size (Header 6) to emphasize the state’s main headline. While choosing the large title variation is optional, we recommend using it in scenarios where the illustrated message is placed in a larger container with ample space. When the illustrated message is placed in a full-page section, large dialog, or large card, it could be beneficial to use the large title variation to make the headline more noticeable to the user. The illustrated message title and description text can align left, center, or right, depending on the use case.

*Message Text Variations 20 (image omitted)* <!-- offline: ../../../media/illustrated-message-20-15ac1fc5.png -->

*Illustrated messages with the large title variation*

### Call-to-Action Variations

The call-to-action buttons can take on a variety of styles depending on the use case. While the button style is flexible, we recommend maintaining consistent button styling across the application.

*Call-to-Action Variations 21 (image omitted)* <!-- offline: ../../../media/illustrated-message-21-c776a6c8.png -->

*Illustrated messages with mixed button styling and call-to-action layout*

## Resources

Development: [Illustrated Message](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/illustrated_message.html)

SAP Fiori for iOS: [Illustrated Message](https://www.sap.com/design-system/fiori-design-ios/components/feedback/illustrated-message)

SAP Fiori for Web: [Illustrated Message](https://www.sap.com/design-system/fiori-design-web/ui-elements/illustrated-message)
