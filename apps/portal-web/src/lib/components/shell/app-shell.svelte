<script lang="ts">
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import * as Sheet from "@aksara/ui/ui/sheet";
  import type { Snippet } from "svelte";
  import { navigation } from "#lib/navigation.ts";
  import { saveSidebar } from "./preferences.ts";
  import Sidebar from "./sidebar.svelte";
  import Topbar from "./topbar.svelte";

  type Props = {
    actor: { name: string; email: string };
    sidebar: "open" | "collapsed";
    /** The own open Lembaga and the active one. */
    tenants?: { id: string; name: string }[];
    active?: { id: string; permissions: string[] } | null;
    onSwitch?: (id: string) => void;
    /** The text of a failed switch. */
    notice?: string | null;
    onSignedOut: () => void;
    children: Snippet;
  };
  let {
    actor,
    sidebar,
    tenants = [],
    active = null,
    onSwitch = () => {},
    notice = null,
    onSignedOut,
    children,
  }: Props = $props();
  const groups = $derived(navigation(active));

  // The server gives the start; after that this tab owns the value.
  // svelte-ignore state_referenced_locally
  let collapsed = $state(sidebar === "collapsed");
  let menuOpen = $state(false);

  function toggle() {
    collapsed = !collapsed;
    void saveSidebar(collapsed ? "collapsed" : "open");
  }

  function shortcut(event: KeyboardEvent) {
    if (!(event.metaKey || event.ctrlKey) || event.altKey || event.shiftKey) return;
    if (event.key.toLowerCase() !== "b") return;
    event.preventDefault();
    toggle();
  }
</script>

<svelte:window onkeydown={shortcut} />

<a
  href="#content"
  class="sr-only rounded-md bg-primary px-4 py-2 text-sm text-primary-foreground focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50"
>
  Lewati ke konten
</a>

<Sheet.Root bind:open={menuOpen}>
  <div class="flex h-screen w-full overflow-hidden bg-background">
    <aside class={["hidden shrink-0 lg:block", collapsed ? "w-16" : "w-64"]}>
      <Sidebar {collapsed} {groups} />
    </aside>
    <div class="flex min-w-0 flex-1 flex-col">
      <Topbar
        name={actor.name}
        email={actor.email}
        {tenants}
        activeId={active?.id ?? null}
        {onSwitch}
        {collapsed}
        onToggle={toggle}
        {onSignedOut}
      />
      <main id="content" tabindex="-1" class="flex-1 overflow-auto p-4 md:p-6">
        {#if notice}
          <Alert variant="destructive" class="mb-4">
            <AlertDescription>{notice}</AlertDescription>
          </Alert>
        {/if}
        {@render children()}
      </main>
    </div>
  </div>
  <Sheet.Content side="left" class="w-64 gap-0 bg-sidebar p-0 text-sidebar-foreground">
    <Sheet.Title class="sr-only">Menu</Sheet.Title>
    <Sidebar {groups} onNavigate={() => (menuOpen = false)} />
  </Sheet.Content>
</Sheet.Root>
