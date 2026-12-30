# Frontend anti-patterns

| Do not | Do | Rule |
|---|---|---|
| `export let x`, `$:`, `on:click`, `<slot />` | `$props()`, `$derived`, `onclick`, snippets | FT04 |
| `writable()` from `svelte/store` | a class with `$state` in a `.svelte.ts` file, in context | FT04, FT07 |
| `$app/stores`, `$app/environment`, `$env/*`, `$lib/*` | `$app/state`, `$app/env`, `$app/env/private`, `#lib/*` | FT04, FA05 |
| `$effect(() => { total = a + b })` | `const total = $derived(a + b)` | FT05 |
| `$effect` with `fetch` | `createQuery` | FT05 |
| `const { data } = createQuery(...)` | keep the object: `query.data`. Destructuring drops the reactivity | FA06 |
| `createQuery({ ... })` | `createQuery(() => ({ ... }))`: the options are a function | FA06 |
| `export const queryClient = new QueryClient()`, or `new QueryClient()` in a load | `getQueryClient()`: one per tab, one per request on the server | FA07 |
| `export const user = $state(null)` in a module | `event.locals` on the server, context in the UI | FA07 |
| A permission check in `+layout.server.ts` only | a check in each action and endpoint | FS01 |
| `fetch(API_URL)` in a component | a `/bff/*` endpoint | FA02 |
| Return the whole API answer | pick the fields that the page uses | FD02 |
| `prefetchQuery`, `ensureQueryData` | `queryClient.query(options)` | FD05 |
| `invalidateAll()`, `refreshAll()`, or a form without `invalidateAll: false` | `refresh(key)` of `useRefresh()` | FD05 |
| `use:enhance`, `class:active={x}` | `{@attach fromAction(enhance)}`, `class={[x && "active"]}` | FT04 |
| `import type { Handle } from "@sveltejs/kit"` | `from "@sveltejs/kit/hooks"`; `SubmitFunction` comes from `$app/forms` | FT04 |
| `return { search }` in `+page.ts` beside a `+page.server.ts` | `return { ...data, search }` | FD07 |
| `try { redirect(...) } catch { ... }` | `redirect` and `error` throw: call them outside, or throw them again | FD03 |
| A value read once in the script: `const name = data.name` | `const name = $derived(data.name)`: a navigation keeps the component and changes `data` | FT05 |
| Filter an API page in the browser | change the URL and let the API filter | FU06 |
| `?q=budi@...` in the URL | the text in a POST body to `/bff/*` | FS11 |
| `toast.error(...)` | an `Alert` above the submit button | DS-M01 |
| A second copy of server data in `$state` | read the query; keep only the draft in the form | ADR 0007 |
| `Date.now()` or `Math.random()` in markup | a value from the server, or `$props.id()` for an id | FD08 |
