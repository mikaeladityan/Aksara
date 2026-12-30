---
name: frontend-route
description: 'SvelteKit routes and query cache: URL list state, +page.ts prefetch, +layout.ts QueryClient, query keys and options, pagination or infinite mode, invalidation, error and pending pages. Use for a new page, a filter, sort, tab, or stale data — "tambah halaman", "filter hilang saat refresh", "data tidak update".'
---

# Frontend — Routes, URL State, and Query Cache

Rules: FA01, FA06, FA07, FD04–FD07, FS11. Read `frontend-dev-flow` first.
Working code: `../frontend-dev-flow/templates/app/src/` → `lib/query/`, `lib/features/divisions/`, `routes/(app)/divisions/`.

## 1. URL state

```ts
// src/lib/features/accounts/schema.ts
export const accountSearch = z.object({
    status: z.enum(["active", "suspended"]).optional().catch(undefined),
    sort: z.enum(["name", "email", "created_at"]).catch("name"),
    dir: z.enum(["asc", "desc"]).catch("asc"),
    cursor: z.string().max(500).optional().catch(undefined),
});
```

A bad value falls back; it never breaks the page. A filter change drops the cursor and replaces the
history entry. A tab change adds a history entry:
``goto(resolve(`divisions?${toQuery(search)}`), { replace: true, reset: false })``. `resolve` takes a path without the first slash.
`reset: false` keeps the focus and the scroll position.

## 2. Query options

```ts
// src/lib/features/divisions/queries.ts
export const divisionKeys = {
    all: ["divisions"] as const,
    list: (search: DivisionSearch) => [...divisionKeys.all, "list", search] as const,
};

export const divisionListOptions = (search: DivisionSearch, fetcher?: typeof fetch) =>
    queryOptions({
        queryKey: divisionKeys.list(search),
        queryFn: bffQuery<DivisionPage>("/bff/divisions", { search, fetcher }),
    });
```

Every value that changes the answer is in the key. `bffQuery` passes the `signal`, sends `accept: application/json`, and throws a
`BffError` with status and code. The client repeats a lost network only (FD13).

## 3. Prefetch and read

```ts
// +page.ts
export const load: PageLoad = async ({ url, parent, fetch, data }) => {
    const { queryClient } = await parent();
    const search = divisionSearch.parse(Object.fromEntries(url.searchParams));
    await queryClient.query(divisionListOptions(search, fetch)).catch(pageError(url));
    return { ...data, search };
};
```

```svelte
<script lang="ts">
    let { data }: PageProps = $props();
    const divisions = createQuery(() => ({
        ...divisionListOptions(data.search),
        placeholderData: keepPreviousData,
    }));
</script>
```

A component that waits for two queries reads both in one `$derived.by`, each time and before the condition. A query that is skipped once never updates the component, and a `$derived` per
query does not help, because it is lazy (L007).

- **One client per tab.** `lib/query/client.ts` makes it once in the browser, and new for each request on the server. A client made
  in `+layout.ts` itself is wrong: that load runs again, the provider keeps the first client, and the page then has two caches.
- `return { ...data, search }`: `+page.ts` replaces the answer of `+page.server.ts`. Without `...data` the forms are gone.
- `pageError` sends a 401 to the sign-in and shows the 403 or 404 page. Without it, each of them is a 500 page. A secondary panel uses
  `.catch(() => {})` and shows its own error state with "Coba lagi".
- Await only the data that the first paint needs. `await parent()` comes first: the guard of the layout runs there.
- Keep the query object. Destructuring drops the reactivity.

## 4. List modes (FD04)

| Mode | URL holds | Query |
|---|---|---|
| `paged` (default) | filters, sort, cursor | `createQuery` with `keepPreviousData` |
| `infinite` | filters, sort | `createInfiniteQuery` with `maxPages`, a visible "Muat lagi" button, and an `aria-live` count |
| `infinite-virtual` | filters, sort | as above with TanStack Virtual; only for long lists that the user scans |

The user picks the mode per screen. `ui.md` records it.

## 5. After a mutation

- `const refresh = useRefresh()`, then `refresh(divisionKeys.all)`: it invalidates the key here and in the other tabs (FD05, FD10).
- Do not write an optimistic value for access, money, quota, or score.
- Sign-out, session end, account change, and Tenant switch call `queryClient.clear()`.
- A 401 from any query clears the cache and opens `/login?reason=ended&redirect=<page>`.

## 6. Pages for states

- Each page has its own `<svelte:head><title>…</title></svelte:head>` (FU09).
- `+error.svelte` per route group: 403, 404, and a generic page with "Coba lagi".
- The topbar shows a progress line after 1 second of navigation (`navigating` of `$app/state`).

## Check

- [ ] Reload, back, and a shared link give the same list.
- [ ] No name, email, or token in the URL.
- [ ] A test for the schema fallbacks and the key factory.
