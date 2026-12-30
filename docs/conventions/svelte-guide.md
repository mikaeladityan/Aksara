# SvelteKit for a newcomer

For a person who knows web development and not Svelte. The rules are in the `frontend-dev-flow` skill; this page explains why they exist.
A complete small app to read beside it: `.agents/skills/frontend-dev-flow/templates/app/`.

## 1. What runs where

One page has code on both sides. The file name decides.

| File | Runs on | Use |
|---|---|---|
| `src/hooks.server.ts` | server, for each request | session, security headers, the text of every error |
| `+page.server.ts` | server only | form actions |
| `+page.ts`, `+layout.ts` | **both**: server for the first page, browser after a click | start the queries of the page |
| `+page.svelte` | **both**: server makes the HTML, browser takes over | the screen |
| `+server.ts` | server only | the `/bff/*` JSON endpoints |
| `*.server.ts`, `src/lib/server/` | server only; the build stops when browser code imports one | calls to the Rust API |

## 2. One click, step by step

```mermaid
sequenceDiagram
  participant U as Browser
  participant S as SvelteKit server
  participant A as Rust API
  U->>S: GET /divisions (cookie)
  S->>A: the session of this cookie?
  S->>A: GET /admin/divisions (token)
  S-->>U: finished HTML and the data
  Note over U: the page is alive, no second request
  U->>S: POST ?/edit (form)
  S->>A: PATCH /admin/divisions/{id}
  S-->>U: result, or errors at the fields
  U->>S: GET /bff/divisions (the list again)
```

The browser never talks to the Rust API and never sees the token.

## 3. Svelte in five words

| Word | Meaning | Example |
|---|---|---|
| `$props()` | what the parent passes in | `let { row } = $props()` |
| `$state` | a value that changes and that the screen shows | `let open = $state(false)` |
| `$derived` | a value computed from others; always current | `const full = $derived(count >= max)` |
| `$effect` | talk to something outside of Svelte, and clean up. Rare | a map, a stream |
| `{#snippet}` | a piece of markup passed as a value | the action button of an alert |

The script of a component runs **once**, not at every change as in React. So `const name = data.name` stays old after a navigation.
Write `const name = $derived(data.name)`.

## 4. Ten common mistakes

| # | Mistake | What happens | Rule |
|---|---|---|---|
| 1 | A permission check only in the layout | an action and an endpoint run without the layout: anyone can call them | FS01 |
| 2 | A value of a user in a module variable | the server shares the module: the next user gets it | FA07 |
| 3 | `const { data } = createQuery(...)` | the screen stops to update | FA06 |
| 4 | `$effect` to compute or to load | extra renders, loops, old data | FT05 |
| 5 | A form without `invalidateAll: false` | each save loads the whole page again | FD05 |
| 6 | `return { search }` in `+page.ts` | the form data of `+page.server.ts` is gone | FD07 |
| 7 | `redirect()` inside a `try` | the `catch` swallows it: `redirect` works by throwing | FD03 |
| 8 | The whole API answer returned from a load | every field is readable in the page source | FD02 |
| 9 | A filter in `$state` and not in the URL | reload and "back" lose it | FD04 |
| 10 | An example from the web for Svelte 4 or SvelteKit 2 | `export let`, `on:click`, `$lib`, `$app/stores`, and `use:` are old | FT04 |

## 5. Where to look

| Question | Place |
|---|---|
| How does a list, a form, or an error look in code | the example app |
| Which file do I change | `frontend-dev-flow` → Layer → skill map |
| Is it allowed | `references/rules.md` of `frontend-dev-flow` |
| What does Svelte say | <https://svelte.dev/docs>. Check that the page says Svelte 5 and SvelteKit 3 |

Try it: `bun run check:template` builds the example and clicks through it in a real browser.
