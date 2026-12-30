<script lang="ts">
  // What the signed-in layout gives a feature component: a query client, the tab refresh, and the toaster.
  import { Toaster } from "@aksara/ui/toaster";
  import { QueryClientProvider, type QueryClient } from "@tanstack/svelte-query";
  import type { Component } from "svelte";
  import { setRefresh, type Refresh } from "#lib/query/tabs.ts";

  type Props = {
    client: QueryClient;
    onRefresh: Refresh;
    // reason: a test renders any component with its own props
    component: Component<Record<string, unknown>>;
    props: Record<string, unknown>;
  };
  let { client, onRefresh, component: Subject, props }: Props = $props();
  // svelte-ignore state_referenced_locally
  setRefresh(onRefresh);

  let subject = $state.raw<Record<string, unknown>>();
  /** What the component under test exports. */
  export const instance = () => subject;
</script>

<QueryClientProvider {client}>
  <Subject bind:this={subject} {...props} />
</QueryClientProvider>
<Toaster />
