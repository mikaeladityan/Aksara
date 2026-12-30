# UX Writing (UI Text) for SAP Fiori

Rules for writing UI text in SAP Fiori-style enterprise apps (Fiori 1.154), for any stack and any UI language.

> The source guidelines are **US English** only; there are no Fiori-specific text rules for other languages. Rules marked **[EN]** are English-specific; adapt them (see §8).

## Contents

- Voice and tone
- Capitalization [EN]
- Punctuation, symbols, numbers, dates
- Rules per UI text type
- Terminology: standard words and words to avoid
- Variables and string construction
- Wrapping, truncation, text expansion
- Adapting to other languages (e.g. Indonesian)
- Related

## 1. Voice and tone

- An **approachable expert**: functional, concise, purposeful. Not marketing copy.
- **Serious but supportive**: show urgency without anxiety. No humor, slang, emoji or hype.
- **Formal but approachable**: use second person ("you") and short active sentences. No jargon.
- **Respectful**: show only necessary text. Never use guilt or pressure. Match the domain terms and the user's role.
- Messages: plain language, no code. Describe the issue, then give the fix. The best message is often none: prevent the issue.
- Turn negative events into neutral ones. Focus on the solution.
- "Please" **[EN]**: use it only where you would say it naturally, or when the system inconveniences the user.

Do: *Your expense report is ready for approval.* · Don't: *Hurry up! You're about to miss the deadline*

Source: [UX Writing for Notifications](docs/foundations/writing-and-wording/ux-writing/ux-writing-for-notifications.md), [Message Box](docs/ui-elements/message-box.md), [Illustrated Message](docs/ui-elements/illustrated-message.md)

## 2. Capitalization [EN]

- **Title case**: all short texts. That covers labels, headings, page, section, card and tab titles, buttons, tooltips, menu items, column headers, value help, notification titles and email CTAs.
- **Sentence case**: messages, explanations, descriptions, placeholders, illustrated message headline and description, notification descriptions and dialog note prompts.
- Sentence case even in short texts for relative times (*4 days ago*), values that start with a number (*4 items left*) and long statuses or card subtitles (*Material damaged in transit*).
- If you switch a text type to sentence case, do it **consistently** in that context, for example all card subtitles or one radio group.

Source: [UI Text Guidelines](docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md), [Overview Page Texts](docs/foundations/writing-and-wording/ux-writing/overview-page-ui-text-guidelines.md)

## 3. Punctuation, symbols, numbers, dates

| Topic | Rule |
|---|---|
| Period | Use it after complete sentences. Omit it after short or implicit ones (*Leave request created*). Never in placeholders or illustrated message headlines. |
| Colon | After a label that is separate from its value (*Valid From: 09/13/2013*); form controls add it. Never after titles. Keep it inside the translatable string. Use it as a separator instead of concatenation (*Search In: Sales Orders*). |
| Ellipsis | Only on a menu item that opens more options. Not in placeholders, menu buttons or actions that open dialogs (exception: *Browse…*). Busy text is the only other case (*Loading…*). |
| Quotes | Straight double quotes only. Quote UI labels, customer-text variables and user-entered values. Don't quote system IDs or system dates. In titles use a colon (*Select: Products*). |
| Slash | Spaces around it for distinct concepts (*Insurance Type / Tax Rate*). None when the parts qualify one term (*Plan/Actual Costs*). |
| Buttons and labels | No hyphens, colons or parentheses. Use a preposition (*Material Number for Receipt*). |
| Other | No semicolons in messages. No manual hyphens to force a wrap. No `&` (except domain standards such as *S&OP*). `%` is OK. Avoid `< > = ∑` and ambiguous `#`. |
| Abbreviations | Avoid them. Never *Qty*. Write words in full where space allows, and test on phone, tablet and desktop. |
| Plurals | Use separate singular and plural strings, never "(s)" (*expire in 1 day* / *3 days*). Count labels: *Number of Purchase Orders*, or the plural object name. Button counts: *Edit (3)*. |
| Currency and units | ISO codes, not symbols (*EUR*, not *€*). Card subtitles: *(<Unit> <Currency>)*, currency last; never "in EUR". Write uncommon units in full and translate units. |
| Dates | Locale formatters. Prefer the medium format (*Aug 17, 2023*); use relative dates within about ±6 days. For admin labels with relative values, use *Created*/*Changed*. |

Source: [UI Text Guidelines](docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md), [Formatting Dates](docs/foundations/best-practices/ui-elements/formatting/formatting-dates.md), [Units of Measurement](docs/foundations/best-practices/ui-elements/formatting/units-of-measurement.md), [Button](docs/ui-elements/button.md)

## 4. Rules per UI text type

| Type | Rules (✓ do / ✗ don't) |
|---|---|
| App name | Must match the tile title. Transactional apps: verb + plural object (*Manage*, *Approve*, *Process*, *Create*). *My …* for the user's own items. Analytical apps: a noun, never "Analysis". Tile subtitle only to tell apps apart, never to explain. ✓ *Manage Purchase Orders* ✗ *Cash Flow Analysis* |
| Page / overview title | Noun-based. "Overview" is OK; "Overview Page" is not. ✓ *Procurement Center* |
| Card title / subtitle | Title required, 1–2 lines. Subtitle: optional qualifiers, comma-separated. |
| Section / tab headings | Don't repeat the section heading in a subsection. Wizard steps: nouns. |
| Labels | Every form control has one. Short, descriptive, not help text. Use standard labels: *Created By*, *Changed On*, *Valid From/To*, *Phone*, *Mobile*, *Email*. Keep label and value in one string (*Created By: {name}*). |
| Placeholders | Only for an extra hint. Never repeat or replace the label (search fields excepted). No period, no ellipsis. Use *example.com* in URLs and emails. ✓ *Select a building by location* ✗ *Select a product category* under the label *Product Category* |
| Buttons / actions | Imperative verb first, as short as possible. Text-only buttons for business actions. Use a specific verb (see §5). ✓ *Simulate Payment Run* ✗ *Payment Run* |
| Dialog buttons | Name the action for a specific decision. *OK*/*Cancel* only if the action name is too long, with the message as a statement. Avoid *Yes*/*No*. Errors close with *Close*. |
| Confirmation dialog | Title: the action (*Delete*, *Approve*), with a qualifier if ambiguous (*Delete History*). Keep frequent prompts short. ✓ *Approve order 12345?* ✗ *Do you really want to approve order 12345?* |
| Delete prompt | Warning box titled *Delete* with buttons *Delete* / *Cancel*. Body: *Delete <object> <ID>?*. For several objects: *Delete the <n> selected <objects>?* without IDs. |
| Menu items | Title case. Ellipsis only for a submenu. Items don't wrap, so show the full text. |
| Tooltips | Only for icon-only elements or truncated button/link text (component-specific rule; it overrides the general "no tooltip for truncated items"). Verb first (*Expand Header*); toggles use the positive action (*Pin Header*). Never for explanations. |
| Column headers | Singular for one value per row (*Product*), plural for several (*Contacts*). Two values: *Price / Local Currency*. Leave empty cells blank: ✗ "–", "N/A". |
| Selection lists | "Nothing selected" entry first, in parentheses: ✓ *(Not Selected)*, *(No Supplier Selected)* ✗ *(None)*. Filters: *All* first. |
| Messages (any severity) | Short text in the user's words: what happened, then what to do. Move system details to the long text, and don't repeat the short text there. Success messages never say "successfully". Message box titles for informational messages are the severity: *Error*, *Warning*, *Information*, *Success*. Confirmation boxes are titled with the action instead (see the next rows). |
| Error | Give resolution steps, not just the problem. Add a long text if the fix is complex. |
| Warning | No decision: statement + *OK*. Continue?: statement + *OK*/*Cancel*. Specific decision: action + *Cancel* (a question is OK). |
| Success | A short message toast by default. A message box only if the user must copy the content. Never a toast for errors, warnings or prompts. |
| Value state / validation | Say how to fix the field. ✓ *Select a supplier* ✗ *Invalid entry*. Required field: *<Label> is a required field (\*).* Connected fields share one message. |
| Empty state / no data | Replace "No data" with specific text that names the object and hints at the next step. Headline: the reason, one line, no period. Description: 3 sentences max (illustrated message) and 3 lines max (empty-state pattern); meet both. CTA: secondary button or link, never the primary button. ✓ *No products found. Try adjusting your search and filter settings.* |
| Notification (shell bar) | Title: under 40 chars, title case, outcome or action first, no "!". Description: under 80 chars, sentence case, doesn't repeat the title. Reminders: verb + deadline. Alerts: issue + next step. Updates: outcome first. ✗ *URGENT!!! Fix this NOW!* |
| Notification (email) | Subject: under 60 chars, value first (*Approval Needed: PO #990123*). Transactional body: under 240 chars. One CTA, under 25 chars, title case. ✗ *Click Here* |
| Links | Short, precise text. Wrap; avoid truncation, and if truncated, show the full text in a tooltip. |

Source: [UI Text Guidelines](docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md), [Message Box](docs/ui-elements/message-box.md), [Message Toast](docs/ui-elements/message-toast.md), [Label](docs/ui-elements/label.md), [Menu](docs/ui-elements/menu.md), [Link](docs/ui-elements/link.md), [Empty States](docs/foundations/best-practices/global-patterns/designing-for-empty-states.md), [Notifications](docs/foundations/writing-and-wording/ux-writing/ux-writing-for-notifications.md)

## 5. Terminology: standard words and words to avoid

| Use | For | Avoid |
|---|---|---|
| *Create* | Saving a new object (from scratch or from a copy) | *Create New …* |
| *Save* / *Submit* / *Send* | Saving changes / sending to a workflow / sending a request to a person | *OK* where a verb fits |
| *Add* / *Remove* | An existing item or reference in a list | — |
| *Delete* / *Discard* | A saved object / an unsaved draft | — |
| *Copy*, *Copy of <Object>*, *New <Object>* | Creating from existing; temporary titles | *Duplicate* |
| *Cancel*; *Cancel <Object>* + *Don't Cancel* | Stopping a function; the business action and its negative button | *Abort* |
| *Finish* | Completing a process | *Done* |
| *Next/Previous <Qualifier>* | Moving through steps or objects (add a qualifier or a translator note) | *Forward* |
| *Open [app]*, *Open In…* | Navigation | *Launch* |
| *Sign In* / *Sign Out* | Authentication | *Log In/On*, *Log Out/Off* |
| *Export to Spreadsheet* | Export | *Export to Excel* (no product names) |
| *Country/Region* | Lists that may contain disputed territories | *Country* |
| *Email* | — | *E-mail* |

**Inclusive and translatable language.** Use clear, inclusive language. No idioms, slang, wordplay or culture-specific expressions. Avoid *(None)*, which breaks in languages with gendered nouns. Icons and illustrations must make sense worldwide. The docs give no further word list.

Source: [UI Text Guidelines – Word Choice](docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md), [Notifications](docs/foundations/writing-and-wording/ux-writing/ux-writing-for-notifications.md), [Button](docs/ui-elements/button.md)

## 6. Variables and string construction

- Keep the whole message in **one string** with named or numbered placeholders (`{sender}`, `{0}`, `&1`) so translators can reorder it.
- Variables hold only untranslatable data such as IDs, values and technical names. Never words or object types; write separate messages instead.
- Never concatenate fragments (✗ `"Do you want to " + {action} + " the contract?"`). Handle plurals in code.
- Prefer a distinct message per case over one generic reusable message.

Source: [UI Text Guidelines – Messages](docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md), [Notifications](docs/foundations/writing-and-wording/ux-writing/ux-writing-for-notifications.md)

## 7. Wrapping, truncation, text expansion

- **Wrap by default.** Always wrap crucial text, must-read text (consent forms), text of unclear importance, numbers inside sentences, and labels, statuses, links and titles.
- **Truncate** only secondary text or one-line space-saving controls (toolbar titles, complex tables). The full text must be one interaction away: a detail view, *Show More*, or a popover. In list items, don't use a tooltip for this.
- **Wrap then truncate** for teasers and tile titles (2 lines).
- **Never wrap or truncate** standalone numbers (*1,000.00 EUR*). **Button text** never wraps; on a fixed-width button it may truncate, and then always gets a tooltip with the full label.
- **Expansion**: text can be **up to 300% longer** in other languages. Reserve space; widen the layout rather than abbreviate. Re-check after translation and resizing.

Source: [Wrapping and Truncating Text](docs/foundations/writing-and-wording/ux-writing/wrapping-and-truncating-text.md), [Wrapping and Truncation](docs/foundations/interaction/wrapping-and-truncation.md), [Button](docs/ui-elements/button.md), [Label](docs/ui-elements/label.md)

## 8. Adapting to other languages (e.g. Indonesian)

- **Which language** (skill guidance; Fiori doesn't choose one): the language of the project's existing screens, or the one its rules name; otherwise the language the user writes in. A spec written in English doesn't by itself make the UI English. Translate Fiori's standard phrases (*<Label> is a required field (\*).*, *Delete*, *Cancel*) instead of leaving them in English.
- These rules carry over unchanged: verb-first actions, one-string variables, no concatenation, separate plural strings, quoted user values, ISO currencies, locale date formatting and the length limits.
- **[EN] rules to re-map** to the target language's conventions:
  - title case vs sentence case
  - imperative button verbs (German uses the infinitive: *Sichern*)
  - "please"
  - colon form and spacing (French puts a space before the colon; Chinese uses a different symbol)
  - hyphenation
  - gender agreement (the *(None)* problem)
  - qualifiers for *Next*/*Previous*
- Be flexible with style where it makes local text clearer. Add translator notes for ambiguous strings, and check with the translation team.
- Fiori text components support right-to-left (RTL) languages, which mirror alignment and icon and button order. Don't hard-code text direction.

Source: [UI Text Guidelines](docs/foundations/writing-and-wording/ux-writing/ui-text-guidelines-for-sap-fiori.md), [Notifications](docs/foundations/writing-and-wording/ux-writing/ux-writing-for-notifications.md), [Button](docs/ui-elements/button.md), [Dialog](docs/ui-elements/dialog.md)

## Related

- Explanations belong in in-app help, not tooltips: [SAP Companion](docs/foundations/writing-and-wording/web-assistant.md).
