# UI Text Guidelines for SAP Fiori Apps

## Intro

This page contains **product-specific UI text guidelines for SAP Fiori**. It is split into two parts:

- [General guidelines](ui-text-guidelines-for-sap-fiori.md#general-guidelines) that affect multiple floorplans or UI elements
- [Guidelines for specific floorplans or UI elements](ui-text-guidelines-for-sap-fiori.md#guidelines-for-specific-floorplans-or-ui-elements)

### About this guideline

The SAP Fiori UI text guidelines are **not exhaustive**. They build on other writing guidelines at SAP and cover only specific conventions for SAP Fiori applications. The guidelines have evolved on an as-needed basis to clarify questions that have arisen during SAP Fiori app development, or to reiterate points that recur in SAP Fiori app design reviews.

The guidelines are based on US English, the primary source language at SAP. There are no specific SAP Fiori text guidelines for other languages.

### Finding your way

See the content overview at the beginning of each section to navigate.

## General Guidelines

### Content Overview

- [Abbreviations](ui-text-guidelines-for-sap-fiori.md)
- [Application names](ui-text-guidelines-for-sap-fiori.md#application-names)
- [Formatting](ui-text-guidelines-for-sap-fiori.md#formatting)
- [Hyphenation](ui-text-guidelines-for-sap-fiori.md#hyphenation)
- [Punctuation](ui-text-guidelines-for-sap-fiori.md#punctuation)
- [Word choice](ui-text-guidelines-for-sap-fiori.md#word-choice)

### Abbreviations

Using abbreviations

**Limit the use of abbreviations** as much as possible to avoid unnecessary abbreviations appearing on the desktop, where space is often sufficient.

**Test your screens** on all three device types (smartphone, tablet, and desktop) to ensure that you see the labels live in each case. Optimize as required and as far as space allows.

Abbreviating “Quantity”

Do **not** use the abbreviated form *Qty*. Abbreviations in other languages do not work. If there is enough space on the screen, write out the full word.

### Application names

General rules

Ensure that the title of the app (initial screen) matches the title on the tile.

Do **not** use the tile subtitle for explanations. Use the subtitle only for differentiating information.

Background: Explanations are often redundant and will typically be truncated in some target languages.

Do

*Image: You can use tile subtitles to differentiate between similar apps*

Don't

*Image: Don't use the tile subtitles for hints or explanations*

Transactional or hybrid apps

If the user can make changes to the data on the database, **start the app name with a verb**.

Exceptions:

- For employee self-service apps, start the name with ***My***.
- If the key focus of the app is to process items assigned to the user, start the name with ***My***.

Choose a verb that best fits the main purpose of the app:

- For approval apps, start the name with ***Approve***.
- If the app is used primarily for CRUD actions (create, update, delete), start the name with ***Manage***.
- If the focus of the app is on processing documents, start the name with ***Process***.

Use the **plural** for the business object, as the user can generally process more than one object within the app.

Examples:\
:icon-accept *Create Billing Documents*\
:icon-accept *My Timesheet*\
:icon-accept *My Open Worklists*\
:icon-accept *Approve Supplier Invoices*\
:icon-accept *Manage Purchase Orders*\
:icon-accept *Process Sales Orders*

Analytical apps

Use a **noun-based name** and **avoid the word “analysis”** (to avoid unnecessary repetition across all analytical apps).

Exception: If your app offers analytical data that is specific to the current user, you may start the name with ***My***.

Use the **plural** for the business object where it makes sense.

Examples:\
:icon-accept *Journal Entries*\
:icon-accept *Liquidity Forecast*\
:icon-accept *Cash Flow*\
:icon-decline *Cash Flow Analysis*

If your app also allows users to take action after analyzing the data (hybrid app), use the naming guidelines for transactional/hybrid apps.

Overview page

Use a **noun-based name**.

Do **not** use the term “Overview Page”. This is just the name of the floorplan. However, it’s fine to use “Overview” on its own.

Examples:\
:icon-accept *Quality Engineer Overview*\
:icon-accept *My Sales Overview*\
:icon-decline *Quality Technician Overview Page*

### Formatting

Currencies

Use the three-letter currency code instead of the currency symbol. This prevents ambiguity when multiple currencies share the same symbol.

Examples:\
:icon-accept *EUR*\
:icon-accept *USD*\
:icon-decline *€*\
:icon-decline *$*

Case

Unless otherwise specified for individual UI elements, use **title case** for all SAP Fiori user interface short texts (labels, headings, value help texts, and so on), and **sentence case** for all messages and explanations.

Exceptions:\
Use sentence case for:

- Relative times
- Values and statuses that start with a number

Examples:\
:icon-accept *4 days ago*\
:icon-accept *4 items left*

Consider using sentence case if a text is very long, making it difficult to read in title case.

For example, you might have a long [status text](../../../ui-elements/object-display-elements.md), or long subtitles in the cards on an [overview page](../../../page-types/floorplans/overview-page.md).

Examples:\
:icon-accept *Material damaged in transit* (status)\
:icon-accept *Sorted by turnover and region* (card subtitle)

*Image: Status texts in a table column*

If you opt to use sentence case for a certain text type, **use it consistently in your context** (for example, all subtitles for the cards on an overview page, or all the labels for a set of radio buttons or checkboxes).

### Hyphenation

Email

Do **not** use a hyphen for email.

OData service

Hyphenate OData service in German.

Example:\
:icon-accept DE: *OData-Service*

Text wrap

Do **not** add manual hyphens to wrap texts (for example, on tiles or in column headings).

Background: The point at which a text wraps is determined automatically.

### Punctuation

Colon

Colons must always be exposed as translatable strings. Other languages may use a different symbol (for example, Chinese), or require different spacing (such as French, which requires a space before the colon).

Where possible, include the colon at the end of the corresponding natural language string.

#### Colons after field labels

Place a colon after the field label if the field label and value are visually separate and do not form a running phrase or sentence.

Examples:\
:icon-accept *Description: Laser Jet Printer*\
:icon-accept *Valid From: 09/13/2013*\
:icon-accept *Forwarded by Joe Bloggs*

For form fields, the colon is added automatically by the UI control. For other field labels, the colon must be added manually by the app development team.

Do not add a colon after titles (for example, in an [object page header](../../../page-types/floorplans/object-page.md#dynamic-page-header-mandatory)).

#### Colon as a separator

Use a colon to separate concatenated texts that would otherwise be hard to translate.\
Note: If possible, avoid concatenated texts in the first place.

Example:\
:icon-accept *Search In: Sales Orders*

This format ensures that the verb comes at the beginning in all languages and is never truncated.

Ellipsis (…)

Use the ellipsis (…) if a menu item leads to a set of further menu options.

Do **not** use the ellipsis:

- In placeholders (input prompts) in entry fields.\
  These are texts that show for empty field values, but disappear as soon as the user starts typing or selects a value.
- In menu buttons.\
  Here, the dropdown arrow already indicates that there are multiple selection options.
- In labels for actions that open a follow-on dialog or screen. Exception : Consider using an ellipsis if it’s standard practice to do so (for example, *Browse…* to select files).
- To indicate a busy state. SAP Fiori normally uses a graphical [busy state](../../best-practices/ui-elements/busy-handling.md) rather than text. If a text is used, check with your UX designer. Exception : If a text is required, add an ellipsis at the end to indicate that the user must wait (for example, *Loading…*).

Don't

*Image: Don't use the ellipsis in placeholder texts*

Don't

*Image: Don't use the ellipsis for menu buttons*

Period

Many SAP Fiori apps use texts from back-end systems that were written without an ending period, based on the ABAP guidelines. To avoid changing (and retranslating) many legacy texts, we have adopted the following approach for SAP Fiori:

Use periods at the end of **complete** sentences:

- If your sentence is **written out in full** with all its grammatical components, use a period.\
  Rule of thumb: Add a period if your text is obviously incorrect without one.\
  Examples:\
  :icon-accept You don’t have authorization to view this page.\
  :icon-accept To start, enter your filter settings.

- If your sentence is **incomplete**, written in **short form** (implicit sentence), or **very short**, leave out the period.\
  Rule of thumb: The text does not look “wrong” without a period.\
  Examples:\
  :icon-accept *Leave request created*\
  :icon-accept *No matching items found*

Exceptions:

- **Placeholders**: Do not use a period for placeholders (input prompt texts).\
  Reason: This avoids a mixture of prompt texts with and without periods on one page.\
  Examples:\
  :icon-accept *Enter an alphanumeric key*\
  :icon-decline *Enter a 3-digit code.*

- **Illustrated messages**: Never use an ending period in the headline for an illustrated message, even if it’s a complete sentence.\
  For more information, see [Illustrated Message – Headline](../../../ui-elements/illustrated-message.md).

Do

*Image: Illustrated message headline without a period*

Don't

*Image: Don't use an ending period in the illustrated message headline*

Punctuation in buttons and labels

Avoid using hyphens, colons, or parentheses in button texts. Use a preposition instead.

Examples:\
:icon-accept *Material Number for Receipt*\
:icon-decline *Material Number – Receipt*

Quotation marks

If you need to set off a text in quotes, use double quotation marks.

In the system, always use straight quotes ("…"). Typographical (smart) quotes can lead to errors.

#### Messages / Descriptions

Use quotation marks if:

- Your message or description quotes a label or text on the UI.\
  Example:\
  :icon-accept *To start, set the relevant filters and choose "Go".*

- The string contains a **dynamic text variable** for a **customer text**, such as a product name.\
  Without quotes, text variables can result in incorrect grammar and make the text difficult to read.\
  Examples:\
  :icon-accept *Material "Soft copper pipe 10 mm" is out of stock.*\
  :icon-accept *Staffing requirements have changed for project "Quartz".*

- The string cites **a value selected or entered by the user**. This can be a text string, date, or number.\
  Quotes help to highlight the user’s entry.\
  Examples:\
  :icon-accept *"December 25, 2020" is not a working day.*\
  *:icon-accept "2026" is not in the current planning cycle.*

- Your string contains any other variable that may cause grammatical or legibility issues without quotes.

Do not use quotation marks if:

- The string contains a variable for a **system-generated object ID**.\
  IDs are typically numeric or alphanumeric and do not affect the grammar of the text.\
  Example:\
  :icon-accept *Purchase order 12345678 was deleted.*

- The string contains a variable for an **absolute date** that is provided by the system.\
  Example:\
  :icon-accept *Your license is due to expire on May 2, 2021\.*

- Your string contains a variable that can be inserted without compromising the grammar or legibility of the text in any language.

Other considerations:

- If your string contains multiple variables that all need to be set off with quotes, texts can become difficult to read. Consider alternative formats, such as listing the variables in parentheses or below the main text.
- Do **not** use text variables for system parameters, such as object types or categories. Use a generic term or write separate messages for each case.

#### Titles

Avoid using quotation marks for concatenated title texts with text variables. Use a colon instead. If in doubt, check with your translation team.\
Note: If possible, avoid concatenated texts in the first place.

Example:\
:icon-accept *Select: Products*\
:icon-decline *Select "Products"*

Slash

Apply the following spacing rules for slashes.

#### Distinct Concepts

If you are using a slash **to separate terms for distinct concepts**, include a space before and after the slash. In this case, all the text before the slash belongs to one concept, and all the text after the slash belongs to another.

Use cases in SAP Fiori include:

- Two adjacent field labels in a form.
- Two labels in a table column header.
- Slashes to separate items in a breadcrumb.\
  Note: This is an exception. Normally, SAP Fiori uses commas to separate listed items.

Examples:\
:icon-accept *Insurance Type / Tax Rate*\
:icon-accept *Amount in Local Currency / Due Date*\
:icon-decline *Amount in Local Currency/Due Date*

*Image: Adjacent field labels in a form ('Postal Code' and 'City')*

*Labels for adjacent fields in a form ('Postal Code' and 'City')*

*Image: Two values in one column ('Division' and 'Plant')*

*Image: Items in a breadcrumb*

*Items a breadcrumb*

#### Qualifying Terms

If all the texts separated by a slash (or slashes) qualify a term that precedes or follows, do not include a space before and after the slash.

Examples:\
:icon-accept *Plan/Actual Costs* (both *Plan* and *Actual* relate to costs)\
:icon-accept *Configure Rules and Approved List of Suppliers/Manufacturers* (list contains both suppliers and manufacturers)\
:icon-decline *Configure Rules and Approved List of Suppliers / Manufacturers* (*Manufacturers* is not a standalone concept here)

Note: Even if you can use a slash to avoid redundancy (as in *First/Last Name*), we still recommend writing out both labels in full in forms and column headers if you have the space (*First Name / Last Name*).

In tile subtitles, space is very limited. You may need to leave out spaces before and after a slash even if the concepts are distinct.

However, you should be sure that the text can’t be misunderstood, especially if you are using compound terms.

Also bear in mind that if space is already tight in English, there may still not be space for the translated text.

Symbols

Do not use ampersands (\&) in SAP Fiori apps or app names.

Exception:\
The use of an ampersand or other symbol is a widely-accepted standard in your business domain. For example, the short form S\&OP is commonly used for sales and operations planning.

You can use other common symbols, such as %, but avoid more technical or mathematical symbols, such as ∑, \<, \>, =.

Avoid using symbols that can have multiple meanings (for example \# can be a number, a metadata tag, or a phone extension number).

Bear in mind that symbols can be difficult to translate.

Examples:\
:icon-accept *% Confirmed*\
:icon-accept *Due in less than 5 days*\
:icon-accept *SWIFT Code: DEUTDE8L875*\
:icon-decline *Due in \< 5 days*\
:icon-decline *SWIFT \# DEUTDE8L875*

### Singular and Plural

Messages, descriptions

If messages or descriptions contain a number variable, differentiate between singular and plural cases, depending on the value.

Don’t use parentheses “(s)” to express the plural. This won’t work in all languages.

Examples:\
:icon-accept *Your subscription is due to expire in 1 day.*\
:icon-accept *Your subscription is due to expire in 3 days.*\
:icon-decline *Your subscription is due to expire in 1 day(s).*

Labels for number values (count)

If a label describes a number value (count), write the label as follows:

Where appropriate, indicate the type of value in the label text.

Examples:\
:icon-accept *Number of Purchase Orders*\
:icon-accept *Order Quantity*

If space is limited, and the label contains only the name of the object or item, use the plural to cover all possible values (0, 1, or more).

Do

*Image: Table title with count / column heading for count*

Do

*Image: Tab labels with count*

### Word Choice

#### Actions for requests

| Action | Description |
|---|---|
| Approve | Grant permission (for example for budget or vacation). |
| Reject | Refuse permission. |
| Accept | Accept invitation. |
| Decline | Decline invitation. |
| Forward | Forward a request to a manager or decision-maker. |

#### Completing an action

| Action | Description |
|---|---|
| Create | Save a **new** object to the database. It doesn’t matter how the object was created (from scratch, or by adapting a copy of an existing object). *Create* is used in both cases. |
| OK | Confirm settings that may or may not have been changed (for example, filter settings for a table).<br>Note: A specific verb is preferable (such as *Save*). |
| Save | Standard action for saving changes to **existing** objects when no workflow is being triggered. |
| Save and Next | Continue to the next screen or object.<br>We recommend adding a qualifier. While “Next” works as a standalone label in English, other languages may require a qualifier.<br>If you don’t add a qualifier in the English source text, add a note for translators to provide the context.<br>Examples:<br>*Save and Next Page*<br>*Save and Next Item*<br>*Save and Next Customer*<br>*Forward* |
| Submit | Submit to a workflow (for example, for manager approval). |
| Send | Send a request to another person, especially in employee apps (for example, a vacation request). |
| Next | Continue to the next screen or object.<br>We recommend adding a qualifier. While “Next” works as a standalone label in English, other languages may require a qualifier.<br>If you don’t add a qualifier in the English source text, add a note for translators to provide the context.<br>Examples:<br>*Next Page*<br>*Next Item*<br>*Next Customer*<br>*Forward* |
| Finish | Trigger the completion of a workflow or process.<br>Examples:<br>*Finish*<br>*Done* |

#### Stopping or interrupting an action

| Action | Description |
|---|---|
| Cancel | User action to stop a system function before it has been completed. |

#### "Cancel” as a business action

| Action | Description |
|---|---|
| Cancel &lt;Object&gt; | If “cancel” is being used as a business term, include the object type.<br>Examples:<br>*Cancel Job*<br>*Cancel Purchase Order*<br>*Abort* |
| Don’t Cancel | In confirmation dialogs, as negative path action for “Cancel &lt;Object&gt;”.<br>Example:<br>Confirmation message: Cancel invoicing job JOB_12345678?<br>Primary action: *Cancel Job*<br>Negative action: *Don’t Cancel* |

#### Navigation actions

| Action | Description |
|---|---|
| Back | Go back to the previous screen. |
| Next | Continue to the next screen or object (for example, in a workflow with a sequence of activities, or when navigating to the next image in a carousel).<br>We recommend adding a qualifier. While “Next” works as a standalone label in English, other languages may require a qualifier.<br>If you don’t add a qualifier in the English source text, add a note for translators to provide the context.<br>Examples:<br>*Next Page*<br>*Next Item*<br>*Next Customer*<br>*Forward* |
| Previous | Navigate back to the last object or image (for example, the previous image in a carousel).<br>We recommend adding a qualifier. While “Previous” works as a standalone label in English, other languages may require a qualifier.<br>If you don’t add a qualifier in the English source text, add a note for translators to provide the context.<br>Examples:<br>*Previous Image*<br>*Previous Product*<br>*Previous Item* |

#### Contact details

| Label | Description |
|---|---|
| Phone | Landline phone |
| Mobile | Cell phone |
| Email | Email address |

#### Creating an object or item

| Action | Description |
|---|---|
| Add | Add an existing item to a list.<br>Example:<br>*Add Contact* (for example, add a contact from the global address book to a list of my contacts) |
| Create | Create a new object (either from scratch, or by adapting a copy of an existing object).<br>Example:<br>*Create Purchase Order*<br>*Create New Purchase Order* |
| Create and New | Create an object from scratch and return to the create screen to add another new object.<br>We recommend adding a qualifier. While “Create and New” works as a standalone label in English, other languages may require a qualifier.<br>If you don’t add a qualifier in the English source text, add a note for translators to provide the context. |
| New &lt;Object&gt; | Title of an object until the name has been defined (for example, on an object page or “create” dialog).<br>Example:<br>*New Purchase Order* |
| Copy | Replicate data from one place to another.<br>Use case 1: Copy and Paste<br>Use case 2: Create a new object or item based on an existing one. In this case, the user adapts the core data copied from an existing object.<br>Do **not** use *Duplicate*. |
| Copy of &lt;Object&gt; | Title of a new object until the name has been defined.<br>Example:<br>*Copy of Purchase Order 12345678* |

#### Use of “Country”

| Label | Description |
|---|---|
| Country/Region | Do not use the label *Country* for politically controversial territories or special regions.<br>This affects all values or selection lists that may contain such territories.<br>An alternative label might be *Country/Region*, depending on your context. |

#### Exporting content

Use the following standard labels for download icons in a toolbar.

| Action | Description |
|---|---|
| Export to Spreadsheet | Export to a spreadsheet application.<br>Don’t refer to specific products.<br>Example:<br>*Export to Excel* |
| Export to PDF | Export as a PDF file. |

#### Global actions

Use the following standard labels for the global actions toolbar.

| Action | Description |
|---|---|
| Copy | Copy the current object to create a new object. |
| Edit | Make changes to an existing object. |
| Delete | Delete the current object. |
| Share | Tooltip for the *Share* icon. |

#### Local actions – table toolbar

Use the following labels for standard actions in the table toolbar.

| Action | Description |
|---|---|
| Add | Add an existing object or item to a list. |
| Copy | Copy the selected object to create a new object. |
| Create | Create a new object or item. |
| Edit | Make changes to the selected object. |
| Delete | Delete the selected object. |
| Sort | Tooltip text for the *Sort* icon. |
| Filter | Tooltip text for the *Filter* icon. |
| Group | Tooltip text for the *Group* icon. |

#### Navigation

| Action | Description |
|---|---|
| Back | Go back to the previous screen. |
| Open [app] | Open an SAP Fiori app.<br>Note: In the SAP Fiori environment, use the term “open” rather than “launch”. |
| Open in | Open the current item in another app. |
| Open In… | Show a list of apps in which the current item can be opened. |

#### “No Data” texts

| Use case | Guideline |
|---|---|
| No data is available | When no data is available for the selection or filter criteria entered by the user, SAPUI5 displays a “No data” text by default. **Replace the “No data” text with a more specific text**:<br>• Where appropriate, refer to the business object handled by your app.<br>• If the user needs to change a setting to see data, offer a hint.<br>Examples:<br>*No matching products found* (for example, in the list of a list-detail app)<br>*No products found. Try adjusting your search and filter settings.* (for example, when no items are found for the selected filter criteria in a list report table) |

#### Object administration

Standard labels

For object admin data, use the following standard labels:

- ***Created By***
- ***Created On***
- ***Changed By***
- ***Changed On***

- If your app family has consistently used different labels (such as *Last Changed By* or *Last Changed On*), consider using the existing labels for new apps to avoid inconsistencies.
- If you are showing a relative date (such as *Today* or *Yesterday*), or a mixture of relative and absolute dates, use the labels *Created* and *Changed* instead of *Created On* and *Changed On*.

Translation

To ensure translatability, the label and value placeholder must be in **a single text string**.

Example:\
:icon-accept *“Created By: \<variable for name\>”*

Combined date/time fields

In many apps, the date is the main reference point, even if both the date and time are shown. In this case, use the field labels *Created On* and *Changed On.*

If the time is an important reference point for users, include both elements in the label:\
*Created On / Created At* (or shorten to *Created On/At*)\
*Changed On / Changed At* (or shorten to *Changed On/At*)

Do not use *Created At* and *Changed At* as labels for joint fields where the date comes first.

If users need to scan the exact times, consider using a separate field for the time to make scanning easier:\
*Created At*\
*Changed At*

SAP S/4HANA: Do **not** use separate fields for the date and time. Always use the combined date/time stamp for the relevant time zone.

*Operation Start: 06.02.2022, 19:47:25 America/Chicago*

#### Please

| Use case | Guideline |
|---|---|
| Standard interaction and processes | Use “please” judiciously.<br>Do not use “please” unless you would also use it naturally in a spoken conversation. Base your decision on your target group and language. |
| System constraint or error | Consider using “please” if you are inconveniencing the user. |

#### Removing and deleting items

| Action | Description |
|---|---|
| Delete | Delete the **object or item itself**. Use *Delete* if the object or item has already been **actively** saved.<br>Example:<br>Delete an order from the database. |
| Discard | Discard a draft for a new object, or draft changes to an existing object. Use *Discard* if the object or item has **not yet been actively saved** by the user.<br>Example:<br>Discard the changes you started making to the measurements for product A. |
| Remove | Remove the **reference to an item**.<br>Example:<br>Remove contacts from a distribution list. |

#### Setting favorites

The tooltip label for the :icon-favorite*Favorite* icon depends on how the app handles favorites:

| Action | Description |
|---|---|
| Mark as Favorite | Flag an item as a favorite without adding it to a list of favorites. |
| Add to Favorites | Flag an item as a favorite and add it to a list of favorites that the user can call up independently. |

For more information, see [Flag and Favorite](../../../ui-elements/flag-and-favorite.md) and [Object Marker](../../../ui-elements/object-display-elements.md).

#### Showing more information

| Action | Description |
|---|---|
| Show Details | Show more information within the same page or dialog (for example, a message long text within a message dialog). |
| View Details (Charts) | Display additional information about a chart. |
| Show More | Expand a list or screen area. |
| Show Less | Collapse a list or screen area. |
| Show All | Show all the items in a list. |

#### Signing in and out

| Action | Description |
|---|---|
| Sign In | Standard label for logging into SAP applications.<br>*Sign In*<br>*Log In*<br>*Log On* |
| Sign Out | Standard label for logging out of SAP applications.<br>*Sign Out*<br>*Log Out*<br>*Log Off* |

#### Validity period

| Label | Guideline |
|---|---|
| *Valid From*<br>*Valid To* | For a validity period, use the labels ***Valid From*** and ***Valid To***.<br>If you have only one label for both values, use the label ***Valid From/To***. |

## Guidelines for Specific Floorplans or UI Elements

#### Content Overview

- [Action](ui-text-guidelines-for-sap-fiori.md#action)
- [Display elements](ui-text-guidelines-for-sap-fiori.md#display-elements)
- [Messages](ui-text-guidelines-for-sap-fiori.md#messages)
- [Object page](ui-text-guidelines-for-sap-fiori.md#object-page)
- [Tables](ui-text-guidelines-for-sap-fiori.md#tables)
- [User input](ui-text-guidelines-for-sap-fiori.md#user-input)
- [Wizard floorplan](ui-text-guidelines-for-sap-fiori.md)

### Action

Button

Formulate button texts as actions, starting with a verb, and keep them as short as possible.

Examples:\
:icon-accept *Approve Order*\
:icon-accept *Simulate Payment Run*\
:icon-decline *Payment Run*

### Display Elements

Tooltip

Note: Tooltips appear only on desktop devices, and not on mobile/touchscreen devices.

Use tooltips only to show the labels for elements that have no text, such as icons.

Use title case.

**Icon buttons**

If the icon represents an action, formulate the tooltip as an action, starting with a verb.\
Exception: Standard labels used across the IT industry, such as *Settings*.

Describe the action that will be triggered by pressing the button. For example, :icon-slim-arrow-down *Expand Header*, :icon-slim-arrow-up *Collapse Header*.

If the icon button is a [toggle button](../../../ui-elements/button.md) that merely changes its state (same icon button, “on” or “off” state), always use the positive action for the label. For example, :icon-pushpin-off *Pin Header* for both pinned and unpinned states.

**Don't use tooltips if:**

- A text label already exists. Do not create (redundant) tooltips for field labels that are written out in full and visible on the desktop.
- You want to abbreviate a text label. Instead, write the label out in full and ask development/UX to allow enough space for texts in all languages to avoid truncation. Always aim for a responsive solution that will allow users to view the full text on all devices.
- You want to provide an explanation. For embedded help, use the SAP Companion instead.

Examples:

:icon-accept :icon-action *Share*\
:icon-accept :icon-excel-attachment *Export to Spreadsheet*\
:icon-accept :icon-full-screen *Maximize*\
:icon-accept :icon-exitfullscreen *Minimize*\
:icon-decline Displays the orders you have already processed (additional tooltip for “Completed” label)

For more information, see [Using Tooltips](../../best-practices/ui-elements/using-tooltips.md).

### Messages

SAP Fiori uses a variety of [messaging elements](../../best-practices/global-patterns/messaging/messaging.md) for different purposes. This section covers general guidelines for SAP Fiori messages, as well as text guidelines for specific message types.

#### General Message Guidelines

| Topic | Guideline |
|---|---|
| “Please” | Avoid overusing “please” in message texts. For example, it’s often not necessary when asking users to correct their entries.<br>Examples:<br>*The system is currently unavailable. Please try again later.*<br>*Include at least one symbol in your password.* |
| Singular/plural | Use separate strings for singular and plural cases. Do not use “(s)”. |
| Semicolons | Don’t use semicolons to separate phrases in a message text. Instead, use two separate sentences ending with periods.<br>Although semicolons are not incorrect, you are unlikely to see semicolons in modern mobile app interfaces. |
| Variables | Use a single string for messages, including variables. This is necessary to enable translators to change the word order for other languages.<br>If you need to set off text variables in messages, use double quotation marks. Do not use text variables. This can lead to grammatical errors in other languages.<br>Examples:<br>*“ of items were processed.”*<br>*“This item was closed on by .”*<br>*“The item was deleted by” \+ “”* (two concatenated strings)<br>*“The was deleted.”* (the article for an unknown business object name cannot be translated correctly)<br>Before using variables, consider using distinct error messages for each use case. This often allows you to write a friendlier text that is easier to read and translate than a text designed for reuse. |

#### Form Field Validation

Instruct the user what to do to correct the error. Avoid generic error messages.

Examples:\
:icon-accept *Select a supplier*\
:icon-decline *Invalid entry*\
:icon-decline *Enter a valid value*

If a value for a **required field** is missing, use the standard formulation:

\<Field Label\> is a required field (\*).

Example:\
:icon-accept *Email is a required field (\*).*

For more information, see [Form Field Validation](../../../ui-elements/form-field-validation.md).

#### Message Box

| Topic | Guideline |
|---|---|
| Heading | For **message** dialogs, use only the standard headings: ***Error***, ***Warning***, ***Information***, ***Success**.*<br>For **confirmation** dialogs, use the imperative of the **action being confirmed.** If the context is clear, only use the verb.<br>Examples:<br>*Delete*<br>*Approve*<br>If the verb alone would be ambiguous, add a qualifier.<br>Example:<br>*Delete History*<br>**Special Case: Confirming Deletion**<br>Delete confirmations use a warning message box with ***Delete*** as the heading and button. See Delete Message. |
| Message text | Avoid showing system or configuration details in a message short text. Move technical information to the long text.<br>Do not repeat the short text in the long text. Otherwise, the text shows twice when the long text is expanded.<br>**Confirmation prompts**: If your target user is likely to see the message frequently, use a short form that’s easy to scan.<br>Examples:<br>*Approve order 12345?*<br>*Do you really want to approve order 12345?*<br>**Confirmation prompts**: If the confirmation dialog allows the user to enter a note, use sentence style for the input prompt.<br>**Success messages**: Do not use “successfully.” |
| Buttons | Use **action verbs** for buttons in all dialogs that involve a **decision with a specific action**.<br>Exception: If naming the action takes up too much space, formulate the message as a statement, and use the ***OK***/***Cancel*** buttons. Also consider translation. If the mobile use case is critical for your application, always test on a mobile device.<br>**Error messages**: Use ***Close*** instead of *OK* as the button text for closing an error message. Use ***OK*** if the user is just acknowledging a piece of information or a group of settings.<br>Do not combine questions with *OK*/*Cancel* buttons. Avoid *Yes/No* buttons.<br>Reason: Like *OK*/*Cancel* buttons,*Yes*/*No* buttons force the user to read the whole message text. |

For more information, see [Message Box](../../../ui-elements/message-box.md).

### Object Page

#### Headings

Use title case for the headings in anchors or tabs.

Avoid repeating the section/anchor heading in a subsection heading.

Exception: If you need explicit subsection headers, and the only meaningful term for a subsection is the same as the overall section name, use the same term. Do not use different terms for exactly the same concept. Instead, think about framing your content differently so that the concept for an overall section doesn’t overlap too much with the concept for an individual subsection.

If different apps in your app family group data in similar ways, consider aligning the section headings.

### Tables

#### Column Headings

| Topic | Guideline |
|---|---|
| Column headings with multiple labels | If a table column contains multiple values, use a slash to separate the labels in the column heading. Include a space before and after the slash.<br>Examples:<br>*Price / Local Currency*<br>*Price/Local Currency* |
| Singular vs. plural | Use the singular in the column heading if there is only one entry per table row.<br>Examples:<br>*Product* (each row contains one product)<br>*Contacts* (each row can contain more than one contact) |

#### Table Content

| Topic | Guideline |
|---|---|
| Blank/empty fields | Leave fields without a value blank.<br>Examples:<br>*” “* (blank)<br>*–* (hyphen)<br>*N/A* |
| Table fields with “null” values | If the back end returns a “null” value for a table field, also leave the field blank. In most use cases, it will not be critical for end users to know exactly why a field is not filled (“null” value that is never supplied by the back-end system, or “empty” value that might be filled later).<br>**In exceptional cases only**: If it is critical for your use case to distinguish between “null” and “empty” values, you can consider showing a text for either “null” values or “empty” values.<br>• If you have one or two fields where a value is not available yet, but expected or possible later, a text such as “Pending” or “Not yet available” could give the user a hint.<br>• If you have just one or two fields with “null” values, a standard text “Unknown” could serve as a differentiator. In this case, however, you should ensure that “Unknown” is not a possible value in your dataset.<br>If you are likely to have several “empty” and “null” value fields in your table, we strongly recommend leaving all the fields blank. This makes the table much easier to scan and helps users recognize fields that are actually populated. |

### User Input

#### Input Field

| Topic | Guideline |
|---|---|
| Placeholder | Only offer placeholder text (input prompt) if you need to provide an additional hint. Do **not** repeat the label in the placeholder text.<br>Never use placeholders instead of labels.<br>Use sentence case.<br>Exception: The input prompt describes a format with specific capitalization (for example, lower case for a URL).<br>Do not use a period or ellipsis at the end of the text.<br>Exception: The input prompt describes a format containing a period.<br>Use a consistent style for all input prompts on one page (the style may vary, depending on your use case).<br>For URL or email address placeholders, use the domain ***example.com***.<br>Examples:<br>*Select a building by location*<br>*www.example.com*<br>*[username@example.com](mailto:username@example.com)*<br>*Select a product category* (when the label is *Product Category*) |
| Showing a previous value | If you need to indicate the previous value for a field, add the following text after the field value:<br>***Previously:***<br>Note: This is not a standard feature for forms, but may be required for some use cases.<br>Example:<br>*Supplier: DelBont Industries Previously: Company ABC* |

#### Selection List Options

| Topic | Guideline |
|---|---|
| No options selected | Relevant for: Select, Select Dialog, Table Select Dialog, Radio Button<br>If you need to indicate that none of the options in a list are selected, provide a corresponding text. Show the text at the beginning of the list and place it in parentheses to distinguish it from the other values. Do not leave the entry blank.<br>Use a text that best fits your use case and the content of your list, such as *(Not Selected), (Not Assigned),* or an app-specific text such as *(No Supplier Selected)*.<br>Do not use *(None)*. Although “None” works in English, it is difficult to translate correctly into languages with gendered nouns.<br>Examples:<br>*(Not Selected)*<br>*(Not Assigned)*<br>*(No Product Selected)*<br>*(None)* |
| All options selected | If a list is used for filtering, and you need to indicate that all values are included, offer an *All* option it at the beginning of the list.<br>Examples:<br>*All*<br>*France*<br>*Germany*<br>*Italy*<br>*Spain*<br>Here, *All* indicates that no filters have been set. France, Germany, Italy, and Spain are all included.<br>Relevant for: Select, Select Dialog, Table Select Dialog, Radio Button |

### Wizard Floorplan

#### Wizard Steps

If you are using the [wizard floorplan](../../../ui-elements/wizard.md), formulate the texts for each step as follows:

Use a **noun** for the name of the step (for example, *Customer*). This text appears in 3 places:

- The header of the walkthrough screen (showing all steps)
- The heading for each step on the walkthrough screen
- The heading for each section on the summary screen

Offer an **explanatory text for each step** in the walkthrough screen (sap.m.text). Phrase this text as an instruction (for example, *Enter the payment details*.)\
Note: This explanatory text does not show in the wizard summary.

##
