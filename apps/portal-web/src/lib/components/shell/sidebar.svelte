<script lang="ts">
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import Logo from "#lib/components/logo.svelte";
  import { currentItem, type NavGroup, type NavItem } from "#lib/navigation.ts";

  type Props = { groups: NavGroup[]; collapsed?: boolean; onNavigate?: () => void };
  let { groups, collapsed = false, onNavigate }: Props = $props();
  const current = $derived(
    currentItem(
      page.url.pathname,
      groups.flatMap((group) => group.items),
    ),
  );
  const isActive = (item: NavItem) => item === current;
</script>

<div class="flex h-full flex-col bg-sidebar text-sidebar-foreground">
  <p class={["flex h-14 shrink-0 items-center gap-2 px-4", collapsed && "justify-center px-0"]}>
    <Logo class="h-6 text-sidebar-foreground" />
    <span class={["flex flex-col leading-tight", collapsed && "sr-only"]}>
      <span class="font-bold">Aksara</span>
      <span class="text-xs text-sidebar-accent">Portal</span>
    </span>
  </p>
  <nav aria-label="Menu utama" class="flex flex-1 flex-col gap-4 overflow-y-auto p-2">
    {#each groups as group (group.label ?? "")}
      <div class="flex flex-col gap-1">
        {#if group.label && !collapsed}
          <p class="px-3 text-[10px] font-black tracking-widest uppercase">{group.label}</p>
        {/if}
        {#each group.items as item (item.href)}
          <!-- resolve() reads a leading slash as a route id. reason of the cast: each href is a path of this app. -->
          <a
            href={resolve(item.href.slice(1) as "")}
            aria-current={isActive(item) ? "page" : undefined}
            onclick={onNavigate}
            class={[
              "flex h-10 items-center gap-3 rounded-md px-3 text-sm font-medium outline-hidden focus-visible:ring-2 focus-visible:ring-ring",
              collapsed && "justify-center px-0",
              isActive(item)
                ? "bg-sidebar-accent/15 text-sidebar-accent shadow-[inset_2px_0_0_var(--sidebar-accent)]"
                : "hover:bg-sidebar-foreground/5",
            ]}
          >
            <item.icon class="size-4 shrink-0" aria-hidden="true" />
            <span class={[collapsed && "sr-only"]}>{item.label}</span>
          </a>
        {/each}
      </div>
    {/each}
  </nav>
</div>
