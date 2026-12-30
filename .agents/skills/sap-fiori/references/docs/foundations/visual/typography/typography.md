# Typography – Quartz

## Intro

SAP Fiori uses SAP’s proprietary typeface **72**, with a fallback to a sans-serif system font if 72 can’t be loaded.

Designing 72 from the ground up made it possible to meet SAP Fiori’s typographic requirements, including:

- **Legibility enhancements:** Optimize for screen use.
- **Font styles:** Support a robust typographic hierarchy.
- **Brand voice:** Be credible and humane.
- **Character set:** Accommodate complex content.
- **Language support:** Support Windows Glyph List.
- **Accessibility:** Improve character recognition.

## Typography with 72

“**72**” replaces the default system fonts to improve the typographic system for SAP Fiori applications. The design has been meticulously crafted to portray a look and feel that is more trustworthy, friendly and modern, communicating the visual language of SAP Fiori. The metrics of the system fonts have been kept, to ensure compatibility within all controls. Improvements of the individual characters have been made, which also means that less screen width is required, resulting in reduced truncation issues. With all these enhancements, along with the humanist influences within the fine details, 72 greatly improves the legibility of SAP Fiori applications.

*Image: 72, a bespoke typeface created for SAP*

## Language Support and Fallback to System Font

Language coverage is one of the most important requirements of a typeface, depending on the number of countries in which your applications need to be available. Beyond the languages the font supports, fallback solutions need to be considered. If the defined fonts cannot be displayed when an application initially loads, a fallback font is defined in the style sheet. Defining a fallback to a sans-serif system font that is readily available on every user’s device is a simple solution to load applications in any language. The font stack that is used within the CSS includes 72 with a fallback to system fonts such as Arial and Helvetica in combination, or Roboto for Android.

Here is an example of how theme parameters are used to specify a font stack. Notice that there are two versions of the 72 font; the first is a smaller subset to help improve performance and the second is the full version:

**sapFontFamily**: “72”, “72full”, Arial, Helvetica, sans-serif;

The fallback system fonts also have the advantage of zero loading time, ensuring that there is always a consistent font available that works with the fresh, clean, and minimalist SAP Fiori style. The font stack used comes with a full Unicode solution when special characters are needed. For all the languages that SAP Fiori will need to support, system fonts are available. 72 is integrated into the control set, making customization easy. The font stack can also be modified to achieve an individual result.

## Accessibility

Optimized for screen consumption, 72’s design enhancements increase legibility, readability and ultimately, accessibility. A wider apex and open counters help with character recognition at smaller sizes. Differentiation of character details, such as the number “1” and the lower case “l” versus the capital “I”, makes the characters easier to distinguish and improves the overall reading experience.

*Image: Example of improved accessibility features*

## Headlines and Font Styles for UI Controls

- **Headlines 1 to 6:** Titles are defined in several sizes and styles that help to visually identify the context of application pages or grouped content within the user interface. Examples of headlines include the page title, object header title, list, form, table, chart, timeline, and feed titles. Headlines generally use a regular font weight by default, but this is flexible depending on the control component or application context.
- **Small text**: Used for exceptional use cases within controls, such as time stamps or a unit of measurement. We do not recommend using small text size as the main UI text size within controls.
- **Medium text:** Default text size used in controls, such as buttons, inputs, tables, or a tree.
- **Large text**: Stand-out text controls, such as the author name in a feed, or the file name for a collection of uploaded files.
- **Key performance indicators or custom display sizes:** KPI numbers or custom display text sizes may have individually-specified sizes and font weights depending on the control component or application context. Consider visual accessibility and the typographic hierarchy before choosing any custom size or font weight. Light font weights are recommended only for large sizes that are clearly visible and should never be used for small textual information or labeling. If a UI is specially designed to be visible on very large displays from far away, consider emphasizing key information using a bold font weight.

| 36 px<br>2.25 rem | Header 1 |
|---|---|
| 24 px<br>1.5 rem | Header 2 |
| 20 px<br>1.25 rem | Header 3 |
| 18 px<br>1.125 rem | Header 4 |
| 16 px<br>1 rem | Header 5 |
| 14 px<br>0.875 rem | Header 6 |
| *Headline sizes* |  |

| 16 px<br>1 rem | Large Text |
|---|---|
| 14 px<br>0.875 rem | Medium Text |
| 12 px<br>0.75 rem | Small Text |
| *General font sizes* |  |

## Related Links

72 Showcase

Overview of “**72**“, SAP’s proprietary typeface.

72 is now available to download as part of the UI kit.

SAP Theming Base Content

GitHub repository of SAP themes, including downloadable font files.
