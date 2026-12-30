# Research sources

`feature-discovery` step 2 and `docs/conventions/discovery.md` §2 use this order. A higher
source wins over a lower one. A source never overrides `docs/product-context.md` or a user
decision: list the conflict as a question.

## Source order

| # | Source | Use for |
|---|---|---|
| 1 | Indonesian law and regulation (peraturan.bpk.go.id, jdih.*.go.id) | Personal data (UU 27/2022, PP 33/2026), child participants (PP 17/2025), tax, invoices |
| 2 | Standards bodies (ISO, IEEE, OWASP, W3C) and the official docs of a library at the version in `AGENTS.md` → Stack | Security, accessibility, requirement quality, library behavior |
| 3 | Professional bodies and recognized guides (IIBA BABOK, Scrum.org, Agile Alliance) | Process and business-analysis practice |
| 4 | Documentation of established products in the same domain | How the market solves the same problem |
| 5 | Practitioner articles and posts | Ideas only; confirm with a higher source before it becomes a default |

Cite the title and the URL in the `Practice:` line. Write the date when the fact can change.

## Practice that this flow is built on

| Practice | What this flow takes from it | Source |
|---|---|---|
| Product discovery before delivery | Problem, outcome, and success signal before the design | Planview, "Software Product Delivery Process: Phase-by-Phase Guide", <https://www.planview.com/resources/articles/software-product-delivery-process-a-phase-by-phase-guide-for-technology-leaders/> |
| Requirements capture | Functional, data, security, privacy, and acceptance requirements | IF4IT SDLC, "The 13 Phases", <https://if4it.org/best-practices/systems-development-lifecycle-sdlc/the-13-phases-of-the-if4it-systems-development-lifecycle-sdlc/> |
| Elicitation tasks | Prepare, conduct, confirm, and record the results | IIBA BABOK v3, Elicitation and Collaboration, <https://www.iiba.org/contentassets/c7acae5a90d447dea6c0567a393b9028/all-task-cards-elicitation-and-collaboration.pdf> |
| Example Mapping | Rules, examples, and questions; split a big story | Matt Wynne, "Introducing Example Mapping", <https://medium.com/@mattwynne/introducing-example-mapping-42ccd15f8adf> |
| Definition of Ready | Clear, testable criteria before the work starts | Agile Alliance, "Definition of Ready", <https://agilealliance.org/glossary/definition-of-ready/> |
| Requirement quality | Necessary, singular, unambiguous, complete, feasible, verifiable, traceable | ISO/IEC/IEEE 29148:2018, summary at <https://www.modernrequirements.com/blogs/iso-29148-explained/> |
| Coverage taxonomy and Q → A log | Category status, at most 5 questions, a recommended option, answers applied at once | GitHub Spec Kit, `templates/commands/clarify.md`, <https://github.com/github/spec-kit/blob/portal/templates/commands/clarify.md> |
| Agent interview | The agent interviews the user until the answers form a spec | Claude Code docs, "Best practices", <https://code.claude.com/docs/en/best-practices> |
| Abuse cases in refinement | Misuse of a valid workflow: out of order, repeated, concurrent | OWASP Top 10:2025 A06 Insecure Design, <https://top10.owasp.org/2025/A06_2025-Insecure_Design/>; OWASP Threat Modeling Cheat Sheet, <https://cheatsheetseries.owasp.org/cheatsheets/Threat_Modeling_Cheat_Sheet.html> |
| Specific personal data | Data of children, health data, and personal financial data need stricter processing | UU 27/2022 Pasal 4, <https://pasal.id/peraturan/uu/uu-no-27-tahun-2022/pasal-4> |
