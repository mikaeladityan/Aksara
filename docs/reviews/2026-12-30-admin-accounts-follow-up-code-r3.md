# Code review: admin-accounts follow-up, round 3

Date: 2026-12-30 · Reviewer: Codex CLI `gpt-6-luna`, effort high, read-only · Commit: `c714035`

| Finding | Disposition |
|---|---|
| Medium: H08 reads the documented key from a comment in the body | accepted; fixed test-first. The contract test `every_operation_documents_one_gate` catches the same case on the built document |

## Reviewer text

**Medium — `.agents/skills/backend-verify/scripts/check-backend-rules.ts:326`**: H08 still trusts metadata text inside handler body. If handler lacks `x-permission`, add `/* "x-permission" = json!("orders:write") */` in body and require `OrdersWrite`; checker accepts missing OpenAPI permission metadata. Extract metadata only from cleaned attribute text, bounded before handler function.

VERDICT: CHANGES REQUESTED.
