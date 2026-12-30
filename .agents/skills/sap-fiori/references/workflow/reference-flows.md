# Research reference flows before redesigning a flow

Use this when the request redesigns a flow, asks for a simpler flow, or builds a common ERP process (purchasing, goods receipt, invoicing, stock transfer, approval, returns). Skip it for a Fast edit or a purely visual change.

Start with the [flow library](../flows/README.md). If it has a file for the process, use it and refresh only what is missing or dated. Otherwise research the process with the steps below. Add a library file only when maintaining the skill is in scope.

Other products show how the same process can be shorter. Fiori decides how the result looks and behaves. The project decides the business rules.

## Sources, highest first

1. **Project facts:** requirements, accepted decisions, user answers, data contracts.
2. **[Selected platform guidance](../../SKILL.md#select-the-platform)** for layout and interaction. Use the [Web mirror](../docs/INDEX.md) for desktop and the [Android sources](../mobile/guide.md) for phone, tablet and native Android.
3. **SAP's process for the same task:** [SAP Business One Help](https://help.sap.com/docs/SAP_BUSINESS_ONE), the [SAP Fiori apps library](https://fal.cloud.sap), SAP Help for S/4HANA. Take the steps and document chain, not the screens.
4. **Other ERPs:** [Odoo](https://www.odoo.com/documentation/), [ERPNext](https://docs.frappe.io/erpnext), [Business Central](https://learn.microsoft.com/en-us/dynamics365/business-central/). Take how they shorten the process, never their look.
5. **Interaction research where Fiori is silent:** [WCAG 2.2](https://www.w3.org/TR/WCAG22/), [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/), [GOV.UK patterns](https://design-system.service.gov.uk/patterns/), [Nielsen Norman Group](https://www.nngroup.com/articles/).

Cite the URL and the date read. SAP's help and app library render with JavaScript, so a plain page fetch returns nothing: use a browser tool if the session has one, otherwise ask the user for the page text and continue with the readable sources. Never fill a gap from memory; label a recalled fact `[Unverified]`.

## Steps

1. **Compare.** Put the project's current flow next to two or three references for the same scenario: entry, steps and documents, statuses and approvals, and what keeps each one short.
2. **List the shortcuts** the comparison suggests: prefill or copy from a base document, merge what is seen together, batch repeated work, move rare work off the main path, start where the work starts.
3. **Sort them.** A design shortcut (fewer screens, prefilled values the user can change, merged views) is yours to decide under [design authority](../../SKILL.md#design-authority). A shortcut that changes a business rule (dropping an approval or a document, changing who may act) belongs to the owner: hand it to the project's discovery process, or ask it with its evidence when there is none.
4. **Express the result in Fiori.** Use the [responsive mapping](../web/responsive.md) to pair each desktop floorplan with Android layouts for tablet and phone. Use [Android layouts](../mobile/layouts.md) throughout native apps. Where a reference suggests something Fiori advises against, use the Fiori pattern for the same need. Count the main path before and after on the same scenario, and verify the shorter path with a [Web task walk](../human-centred-workflow.md#walk-the-task) or [native check](../mobile/verification.md).
