# UX Illustrations

## Intro

UX illustrations simplify complex information, enhance comprehension, and boost engagement through visual storytelling in user interfaces. Thoughtful use of illustrations supports a human-centered experience, making interactions feel approachable, relatable, and meaningful.

To be effective, illustrations must reflect cultural, regional, and individual diversity, avoiding stereotypes or misunderstandings. Always pair illustrations with clear written messages, like those in the [illustrated message](../../ui-elements/illustrated-message.md) component, to ensure context and clarity.

*Image: Collage showcasing examples of UX illustrations, including color tokens, illustration guidelines, and illustrations for success and empty state messages.*

*Examples of UX illustrations*

## When to Use

Do

- Use solution-oriented messages.
- Clearly explain empty states.
- Pair illustrations with clear, supportive text.

Don't

- Don’t let visuals overpower text.
- Don't use illustrations for warnings or messages that block users from proceeding.
- Don’t use illustrations to present data or explain complex information.
- Don’t use illustrations to represent functions or statuses. Use icons instead.
- Don’t use illustrations solely for decoration.

Always pair UX illustrations with written messages to ensure they don't take the leading role in the user experience. They should remain supportive and noticeable without obstructing the user's path.

## UX Illustrations for Empty States

UX illustrations are designed to pair solution-oriented messages with visuals to make [empty state](../best-practices/global-patterns/designing-for-empty-states.md) communications more effective and engaging than text alone. To support responsive design and various UI elements, illustrations come in four sizes. Use the [illustrated message](../../ui-elements/illustrated-message.md) component to easily integrate these combinations into your applications.

### Illustration Sizes

#### Large (L)

Size: 320x240px\
Best for full-screen scenarios where maximum visual impact is needed.

*Image: Illustration of a hammock in size L, revealing detailed features not visible in sizes S and XS.*

*Example – Size L*

#### Medium (M)

Size: 160x160px\
Ideal for dialogs and modal windows with moderate space.

*Image: Illustration of a hammock in size M, revealing detailed features not visible in sizes S and XS.*

*Example – Size M*

#### Small (S)

Size: 128x128px\
Designed for compact UI elements, such as medium-sized cards.

*Image: Illustration of a hammock in size S, with simplified features compared to sizes M and L.*

*Example – Size S*

#### Extra Small (XS)

Size: 45x45px\
Suitable for areas with limited vertical space.

*Image: Illustration of a hammock in size XS, with minimal features compared to size S.*

*Example – Size XS*

### Illustration Style

The illustration style is inclusive and human-centered. Each illustration highlights a single main object to maintain focus. Background elements are generally avoided to reduce visual noise and distraction. They're only used when UI elements are needed to reinforce the concept or support the metaphor.

#### Colors

Illustrations follow a defined color system to ensure visual consistency:

- **Background and shadow:** These colors are reserved exclusively for shadows and backgrounds to create visual harmony across illustrations.
- **Muted background elements:** Up to three additional shades of blue are available for background elements that aren’t in focus, helping them blend subtly into the scene.
- **Foreground elements:** Illustration designers can choose from three primary color pairs and a selection of complementary basic colors to bring focus and variety to key illustration components.
- **Accent color:** A single red accent is available for semantic elements (for example, error icons) or subtle highlights within the illustration.

*Image: Color design tokens for the Morning Horizon theme, showcasing color samples for Background, Shadow, Accent, Foreground Elements, Basic Colors, Muted Background Elements, and Skin Colors, along with their theme values.*

*Example – color design tokens for Morning Horizon*

### Illustration Naming

The following naming convention applies across all themes.

|  | Naming Component | Description |
|---|---|---|
| **1** | **Library prefix** | Indicates the source library, such as `sapIllus` for the core library. |
| **2** | **Use case** | Describes the illustration’s purpose or context. |
| **3** | **Size** | Specifies the size: `Large`, `Medium`, `Small`, or `ExtraSmall` |

*Image: Illustration name example: "sapIllus-NoFilterResults-Large", demonstrating naming components joined by hyphens.*

*How to read illustration names*

## Best Practices

### Level of Detail

Illustrations can feature varying levels of detail in both foreground and background elements. In large and medium sizes, all components should appear detailed and dimensional to create depth and richness.

As illustrations scale down, the illustration designer can simplify or adjust elements as needed. For example, when the size of the illustration below is reduced, the number of table columns decreases, and the arrow element becomes thicker to ensure visibility at smaller sizes.

*Image: Illustration for adding dimensions to a chart in different sizes, with detail decreasing as illustration sizes become smaller.*

*Illustrations with different levels of detail as they become smaller*

### Inclusive Objects

Use region-neutral objects and metaphors that are easily understood across various contexts and cultures. Focus on universally relatable metaphors and language, especially when designing for business software, to ensure inclusivity and clarity for a global audience.

Do

*Image: Trophy illustration representing achievement, used as a universally recognizable metaphor.*

Use metaphors that are easily understood everywhere

Don't

*Image: Illustration of a tent, an example of ambiguous or unclear metaphors.*

Don’t use metaphors that are ambiguous or unclear

## Related Links

#### Elements and Controls

- [Illustrated Message](../../ui-elements/illustrated-message.md) (SAPUI5)
- [Illustrated Message](../../ui-elements/illustrated-message-web-component.md) (SAP Web Components)
- [Empty States](../best-practices/global-patterns/designing-for-empty-states.md)
