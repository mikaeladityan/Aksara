<script lang="ts">
  import { onMount } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { enhance, type SubmitFunction } from "$app/forms";
  import { connectTabs, setRefresh, useQueryClient } from "#lib/query/tabs.ts";
  import Button from "#ui/button.svelte";
  import type { LayoutProps } from "./$types";

  let { data, children }: LayoutProps = $props();
  const client = useQueryClient();
  let tabs: ReturnType<typeof connectTabs> | undefined;
  setRefresh((...keys) => tabs?.refresh(...keys));

  // After the answer, when the cookie is gone: the other tabs of this browser load again and see the sign-in.
  const signOut: SubmitFunction =
    () =>
    async ({ update }) => {
      tabs?.signedOut();
      await update();
    };

  // The browser API exists only after the mount. The layout lives as long as the sign-in.
  onMount(() => {
    tabs = connectTabs(client, "admin", data.actor.id);
    return tabs.close;
  });
</script>

<header class="flex items-center justify-between border-b border-border bg-card px-4 py-2">
  <p class="text-sm">{data.actor.name}</p>
  <form method="POST" action="/logout" {@attach fromAction(enhance, () => signOut)}>
    <Button type="submit" variant="outline">Keluar</Button>
  </form>
</header>
{@render children()}
