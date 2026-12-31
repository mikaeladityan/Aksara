<script lang="ts">
  import { onMount } from "svelte";
  import AppShell from "#lib/components/shell/app-shell.svelte";
  import { endSession } from "#lib/components/shell/sign-out.ts";
  import { connectTabs, setRefresh, useQueryClient } from "#lib/query/tabs.ts";
  import type { LayoutProps } from "./$types";

  let { data, children }: LayoutProps = $props();
  const client = useQueryClient();
  let tabs: ReturnType<typeof connectTabs> | undefined;
  setRefresh((...keys) => tabs?.refresh(...keys));

  // The browser API exists only after the mount. The layout lives as long as the sign-in.
  onMount(() => {
    tabs = connectTabs(client, "portal", data.actor.id);
    return tabs.close;
  });
</script>

<AppShell actor={data.actor} sidebar={data.sidebar} onSignedOut={() => endSession(client, tabs)}>
  {@render children()}
</AppShell>
