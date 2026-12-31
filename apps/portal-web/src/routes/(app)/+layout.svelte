<script lang="ts">
  import AppShell from "#lib/components/shell/app-shell.svelte";
  import type { LayoutProps } from "./$types";

  let { data, children }: LayoutProps = $props();
</script>

<AppShell actor={data.actor}>
  {@render children()}
</AppShell>
