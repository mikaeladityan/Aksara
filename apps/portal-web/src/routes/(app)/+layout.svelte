<script lang="ts">
  import { onMount } from "svelte";
  import { afterNavigate, goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import AppShell from "#lib/components/shell/app-shell.svelte";
  import { endSession } from "#lib/components/shell/sign-out.ts";
  import { switchTenant } from "#lib/components/shell/switch-tenant.ts";
  import {
    connectTabs,
    setRefresh,
    setTabsReload,
    setTenantChange,
    useQueryClient,
  } from "#lib/query/tabs.ts";
  import type { LayoutProps } from "./$types";

  let { data, children }: LayoutProps = $props();
  const client = useQueryClient();
  let tabs: ReturnType<typeof connectTabs> | undefined;
  setRefresh((...keys) => tabs?.refresh(...keys));
  setTabsReload(() => tabs?.tenantChanged());

  // The other tabs load again: they show the Lembaga that the session had. This tab keeps no data of it (FD05, FD10).
  async function changeTenant(path: "/" | "/lembaga", text?: string) {
    tabs?.tenantChanged();
    client.clear();
    // resolve() reads a leading slash as a route id. reason of the cast: a path, not a route id
    await goto(resolve(path.slice(1) as ""), { refreshAll: true });
    // After the navigation, which drops the old notice.
    if (text) notice = text;
  }
  setTenantChange(changeTenant);

  let notice = $state<string | null>(null);
  afterNavigate(() => {
    notice = null;
  });
  async function switchTo(id: string) {
    notice = null;
    notice = await switchTenant(id, changeTenant);
  }

  // The browser API exists only after the mount. The layout lives as long as the sign-in.
  onMount(() => {
    tabs = connectTabs(client, "portal", data.actor.id);
    return tabs.close;
  });
</script>

<AppShell
  actor={data.actor}
  sidebar={data.sidebar}
  tenants={data.tenants}
  active={data.active}
  onSwitch={switchTo}
  {notice}
  onSignedOut={() => endSession(client, tabs)}
>
  {@render children()}
</AppShell>
