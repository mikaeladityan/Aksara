---
name: frontend-security-review
description: 'Frontend security gate before commit: permission in every BFF handler and form action, data sent to the browser, cookie, XSS, safeRedirect, origin check, CSP, error leaks, fraud and integrity, uploads, bun audit. Use when a feature or endpoint is done, auth or env changed, or for "aman tidak?", "cek XSS".'
---

# Frontend Security Review (Gate)

**Fixed gate:** run it, record the findings, give each a disposition, and fix the accepted ones
test-first. It does not wait for the user. It stops only for a flow §5 blocker.

Rules: FS01–FS12, FD10, FA02, FA04, FA07, FD02, FF05, FF07, FF08 (`frontend-dev-flow/references/rules.md`). The
Rust API is the authorization boundary. This gate covers the BFF and the browser. Anyone can call an
endpoint or a form action with any input.

## Scope

List every server entry point that the change touches, then read each chain: hook → handler or action →
`<feature>.server.ts` → returned fields.

```bash
grep -rnE 'export const (GET|POST|PUT|PATCH|DELETE|actions|load)\b' apps/<app>/src/routes
```

## Checklist

**Authorization (FS01)**
- [ ] Each `/bff/*` handler and each form action checks the session and the key before other work. A
      layout guard does not cover them.
- [ ] The check names the operation that the function calls (FS12). A self-service call uses `requireActor`.
- [ ] No development bypass, fake actor, or environment flag creates an actor.

**Input (FF05, FS09)**
- [ ] Each body and URL is parsed with Zod. Ids use `z.uuid()`. Strings and arrays have a maximum.
- [ ] No price, total, score, owner, Tenant, status, or permission comes from the client.
- [ ] No GET changes data.

**Data to the browser (FD02, FA07)**
- [ ] The answer names its fields. No token, cookie, `event.locals`, or raw API answer in page data, an
      action result, or a `/bff/*` answer.
- [ ] No request or user data in a module (grep 6o). The `QueryClient` is made per request.
- [ ] A tab message holds the account id and query keys only. An SSE event holds a kind and an id only.
- [ ] Two accounts in one tab: a browser test shows that the second one loads its own data.
- [ ] Sign-out, session end, account change, and Tenant switch clear the query cache.
- [ ] The sign-in and 403 pages do not name the protected record.

**Session and origin (FS02, FS07)**
- [ ] `__Host-` cookie, httpOnly, Secure, SameSite=Lax, path `/`, finite lifetime, one file writes it.
- [ ] The SvelteKit origin check is on. A mutating `/bff/*` endpoint with a JSON body checks `Origin` too:
      SvelteKit 3 checks form types, `text/plain`, and no type, only in a production build. JSON is not covered.
- [ ] No token in browser storage or a URL (grep 6f).

**Content and redirects (FS03, FS04, FS08)**
- [ ] No `{@html}` (grep 6m). Question text and other rich text need the approved sanitizer.
- [ ] `href` and `src` from data allow `https:` and `http:` only. `target="_blank"` has `rel="noopener"`.
- [ ] Every redirect target passes `safeRedirect`.
- [ ] Client code sets `z.config({ jitless: true })`; without it, Zod tries `new Function` and the CSP reports it.
- [ ] The CSP keeps a nonce for scripts, no `unsafe-eval`, and `frame-ancestors 'none'`. A new origin has
      a reason.
- [ ] Private pages and `/bff/*` send `Cache-Control: no-store`.

**Errors and logs (FS06, FS11)**
- [ ] The user sees a known text or the generic text. No stack, SQL, or upstream message.
- [ ] No name, email, exam answer, or token in a log or a URL. A personal search uses a POST body.
- [ ] Secrets come from `$app/env/private`. New variables are in the `.env.example` of the app.

**Integrity (FS10, backend S09–S18)**
- [ ] Each S11 mutation sends one `Idempotency-Key` per form instance. A disabled button is not a guard.
- [ ] A total or a score computed in the browser is display only.
- [ ] A payment return page never marks anything paid.
- [ ] An export comes from the API with its own permission, not from cached rows.
- [ ] An exam timer in the browser is display only. The API decides the end time.

**Uploads and packages**
- [ ] The BFF limits the body size before it reads the file. The API checks the type by magic bytes.
- [ ] A client file name is never a storage key.
- [ ] `bun audit` shows no high or critical advisory. A new package does not repeat an existing one.

## Report

```markdown
## Frontend Security Review — <change>
Entry points reviewed: N (route → permission key)
### 🔴 Must fix
1. **<file>:<line> — <issue> (FS01)** Risk: <what another user can do>. Fix: <change>.
### 🟡 Should fix
### Coverage: the report block of `backend-dev-flow/references/rules/owasp.md`, by exception
### ✅ Checked, no issue
```

Write the evidence to `docs/reviews/<date>-<topic>-fe-security.md`. Then continue with the fixes and the
code review. Under the `orchestrator`, a worker ends with `Outcome: checkpoint`.
