<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = { title: string; children: Snippet };
  let { title, children }: Props = $props();
  const id = $props.id();
</script>

<section aria-labelledby={id} class="flex flex-col gap-3 border-t border-border px-4 py-4">
  <h2 {id} class="text-[11px] font-bold tracking-wide text-muted-foreground uppercase">{title}</h2>
  {@render children()}
</section>
