<script lang="ts">
  import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
  import MenuIcon from "@lucide/svelte/icons/menu";
  import PanelLeftIcon from "@lucide/svelte/icons/panel-left";
  import { Button } from "@aksara/ui/ui/button";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import { page } from "$app/state";
  import { pageLabel } from "#lib/navigation.ts";
  import AccountMenu from "./account-menu.svelte";
  import TenantSwitcher from "./tenant-switcher.svelte";

  type Props = {
    name: string;
    email: string;
    tenants: { id: string; name: string }[];
    activeId: string | null;
    onSwitch: (id: string) => void;
    collapsed: boolean;
    onToggle: () => void;
    onSignedOut: () => void;
  };
  let { name, email, tenants, activeId, onSwitch, collapsed, onToggle, onSignedOut }: Props =
    $props();
  const label = $derived(pageLabel(page.url.pathname));
</script>

<header class="flex h-14 shrink-0 items-center gap-2 border-b border-border bg-card px-2 md:px-4">
  <Sheet.Trigger>
    {#snippet child({ props })}
      <Button {...props} variant="ghost" size="icon" class="lg:hidden" aria-label="Buka menu">
        <MenuIcon aria-hidden="true" />
      </Button>
    {/snippet}
  </Sheet.Trigger>
  <Button
    variant="ghost"
    size="icon"
    class="hidden lg:inline-flex"
    aria-label={collapsed ? "Lebarkan menu" : "Ciutkan menu"}
    onclick={onToggle}
  >
    <PanelLeftIcon aria-hidden="true" />
  </Button>
  <nav aria-label="Lokasi halaman" class="flex min-w-0 flex-1 items-center gap-2 text-sm">
    <span class="hidden shrink-0 text-muted-foreground sm:inline">Aksara Portal</span>
    {#if label}
      <ChevronRightIcon
        class="hidden size-3 shrink-0 text-muted-foreground sm:block"
        aria-hidden="true"
      />
      <span aria-current="page" class="truncate font-bold">{label}</span>
    {/if}
  </nav>
  <TenantSwitcher {tenants} {activeId} {onSwitch} />
  <AccountMenu {name} {email} {onSignedOut} />
</header>
