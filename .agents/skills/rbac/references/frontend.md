# RBAC — frontend

The frontend never names a key (FS12). It names the operation that it calls. The key comes from the contract,
so it cannot differ from the backend.

## The typed map

The build of `packages/api-client` reads `x-permission` and `x-reference` from `openapi.json` and writes
`operations.ts`: a constant from `"POST /admin/accounts"` to its rule, and `can(actor, operation)`. The build stops for an
operation without a gate. The type of the keys is the list of
operations, so a wrong path does not compile. The file is generated and never edited (FD01).

## Server code

```ts
export async function createAccount(event: RequestEvent, input: CreateAccount) {
    await requireOperation(event, "POST /admin/accounts"); // first statement
    return unwrap(await event.locals.api.POST("/admin/accounts", { body: input }));
}
```

- `requireOperation` gives 401 without a session and 403 without the key. A reference passes when one key of
  the actor opens it: `GET /admin/me` returns the open references beside the keys.
- A form action and a `/bff/*` handler call it before they read the body (FS01).
- A function that calls two operations checks both.

## Pages and buttons

- A page load checks the operation that fills the page, and shows the 403 page without it.
- `can(actor, "POST /admin/accounts")` hides an action. The navigation uses the same function.
- A link to the page of B shows only with `can(actor, "GET /admin/positions/{id}")`. Without it, the name of B
  is plain text.
- A form never says "ask for the read permission of B". When a choice does not load, the reference is missing
  in the registry: fix the backend.

## The choice

One combobox component in `packages/ui` serves every reference. It takes `search(q)` and `resolve(ids)`.

- It loads the first 20 on open and searches 300 ms after typing.
- It keeps the id. The label of a stored choice comes from the record, also when it is inactive now. `resolve` is
  for an id in the URL, for example a filter. When it finds nothing, show "Pilihan tidak tersedia" and offer to
  clear it.
- States: loading, no match, and failed with "Coba lagi".
- Query keys: `["options", "position", { q }]`. A change of B invalidates `["options", "position"]`.

## Tests

- [ ] Each handler and action: without a session, and with an actor that lacks the key (FQ04).
- [ ] The form with an actor that holds only the keys of the task: every choice loads.
- [ ] A hidden action still fails when it is posted by hand.
