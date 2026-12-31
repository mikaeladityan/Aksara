<!-- A page with what the signed-in layout gives it: a query cache and the contexts. -->
<script lang="ts">
  import { QueryClient, QueryClientProvider } from "@tanstack/svelte-query";
  import type { Component } from "svelte";
  import { setRefresh, setTabsReload, setTenantChange } from "#lib/query/tabs.ts";

  // `page` and `props` are names of render options, so these two differ.
  type Props = { view: Component<never>; given: object };
  let { view, given }: Props = $props();
  // reason of the cast: each test passes the props of its own page
  const View = $derived(view as unknown as Component<Record<string, unknown>>);

  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  setRefresh(() => {});
  setTabsReload(() => {});
  setTenantChange(async () => {});
</script>

<QueryClientProvider {client}>
  <View {...given as Record<string, unknown>} />
</QueryClientProvider>
