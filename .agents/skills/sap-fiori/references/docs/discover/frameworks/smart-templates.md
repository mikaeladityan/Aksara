# Introduction to SAP Fiori Elements

## Intro

SAP Fiori elements (formerly known as smart templates) provide a framework for the most common application patterns.

The application team selects the relevant floorplan and adds semantic and structural data using metadata annotations. The framework then generates the application screen.

SAP Fiori elements ensure design consistency and compliance with the latest design guidelines, while reducing the amount of frontend code needed to build SAP Fiori apps.

**Info:**

SAP Fiori elements are part of the SAPUI5 delivery.

*SAP Fiori elements – The production line for UIs*

### Supported Floorplans and Layouts

The following floorplans are available as SAP Fiori elements:

- [Analytical list page](../../page-types/floorplans/analytical-list-page.md)
- [List report](../../page-types/floorplans/list-report-floorplan-sap-fiori-element.md)
- [Object page](../../page-types/floorplans/object-page.md)
- [Overview page](../../page-types/floorplans/overview-page.md)
- [Worklist](../../page-types/floorplans/work-list.md)

The SAP Fiori elements framework supports the [dynamic page layout](../../page-types/page-layouts/dynamic-page-layout.md) for all available floorplans. In addition, the [flexible column layout](../../page-types/page-layouts/flexible-column-layout.md) is supported for all available floorplans except the overview page, which is not allowed within the flexible column layout.

SAP Fiori elements use the [global edit flow](../../foundations/best-practices/global-patterns/object-handling/manage-objects-with-the-global-flow.md), which includes [draft handling](../../foundations/best-practices/global-patterns/object-handling/draft-handling.md), or the [local edit flow](../../foundations/best-practices/global-patterns/object-handling/manage-objects-with-local-flow.md) without draft handling. SAP Fiori elements also offer [message handling](../../foundations/best-practices/global-patterns/messaging/messaging.md).

**Info:**

*Overview page*

*List report*

*Worklist*

*Analytical list page*

*Object page*

## Usage

You can use the SAP Fiori elements framework if the floorplan and layout you need for your app design are supported. The overview page floorplan, analytical list page floorplan, dynamic page layout, and flexible column layout are all fully supported. If you want to use the object page or list report floorplans, check the respective guideline articles to see which features are supported for SAP Fiori elements.

If you want to use floorplans that are not supported by the SAP Fiori elements framework, or if you require several features that are not supported by the respective floorplan in SAP Fiori elements, you should go with a freestyle app instead.

One of the big benefits of SAP Fiori elements is the reduction in development effort. This is especially important for features like draft handling or the flexible column layout. If you need these features in your app, you should go with SAP Fiori elements.

For an overview of all available floorplans and layouts, see [Overview – Layouts, Floorplans, and Frameworks](../../page-types/floorplan-overview.md).

For more information on when to use SAP Fiori elements, see the usage guide.

## Responsiveness

The responsiveness of SAP Fiori elements depends on the responsiveness of the floorplans and controls used in your app.

The SAP Fiori elements framework lets you influence the responsiveness of certain controls. For example, you can adapt the overflow behavior of actions and fields in the overflow toolbar, or change the pop-in behavior of columns in a responsive table.

**Hint:**

You can use the priority annotation to influence the responsive behavior of certain controls. This annotation supports the values “high”, “medium”, and “low”.

## Adjustments

The behavior and interaction generally follows the guidelines for the respective floorplan or concept. If the guideline offers choices, the SAP Fiori elements framework offers the most generic option or, where possible, provides different options to choose from.

For example, the default table for list reports is the responsive table (or, for aggregated services, the analytical table). Other table types are offered as well, but have to be actively enabled by the application developer.

Deviations from the guidelines are sometimes necessary due to technical limitations, which are listed in the respective guideline artices. These limitations are usually short term and will be solved in future releases.

**Hint:**

You can adjust certain features by implementing breakouts, by adapting the manifest.json of your app, or through annotations or UI adaptation.

### Mandatory Adjustments

Some UI texts provided by the SAP Fiori element contain generic placeholders. Always replace the default placeholders with an application-specific text. For more information about placeholder texts in SAP Fiori elements, see Replacing Standard UI Texts.

Examples of generic and adjusted texts:

|  | Default Text | Adjusted Example |
|---|---|---|
| List Report | Create Object | Create Sales Order |
| Object Page | New Object | New Sales Order |
| Overview Page | Could not perform action | Unable to approve the request |

## Resources

Want to dive deeper? Follow the links below to find out more about related controls, the SAPUI5 implementation, and the visual design.

#### Elements and Controls

- List Report (guidelines)
- [Object Page](../../page-types/floorplans/object-page.md) (guidelines)
- [Overview Page](../../page-types/floorplans/overview-page.md) (guidelines)
- [Draft Handling](../../foundations/best-practices/global-patterns/object-handling/draft-handling.md) (guidelines)
- [Message Handling](../../foundations/best-practices/global-patterns/messaging/messaging.md) (guidelines)
- [Analytical List Page](../../page-types/floorplans/analytical-list-page.md) (guidelines)
- [Flexible Column Layout](../../page-types/page-layouts/flexible-column-layout.md) (guidelines)
