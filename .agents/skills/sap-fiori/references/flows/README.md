# Business process flows

One file per common ERP process. Each gives a default sequence of steps, compared with how SAP and other ERPs run the same process, and maps each step to a Fiori pattern.

Use the project entities, parties and actions to distinguish purchase orders from sales orders. A generic order list alone does not establish procurement.

The purchase order example maps business steps to Web patterns. Reuse its process for phones, tablets and native Android and select [Android layouts](../mobile/layouts.md) and [actions](../mobile/actions.md) independently.

A flow file links to the blueprint or SAP page for each screen and never restates a UI rule. It lists business-rule variation points as questions for the project and never decides them. If a flow file disagrees with a blueprint or an SAP page, the flow file is wrong: fix it. Project facts and decisions override the default sequence.

To add or refresh a file, follow [reference flows](../workflow/reference-flows.md).

| Process | File | SAP reference | Other ERPs |
| --- | --- | --- | --- |
| Purchase order | [purchase-order.md](purchase-order.md) | Pending | Odoo 18.0, read 2026-12-08 |
