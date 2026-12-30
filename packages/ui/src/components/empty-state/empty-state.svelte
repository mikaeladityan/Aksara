<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = { title: string; description: string; action?: Snippet };
  let { title, description, action }: Props = $props();
</script>

<div class="flex flex-col items-center gap-2 py-8 text-center">
  <h2 class="text-sm font-bold">{title}</h2>
  <p class="text-sm text-muted-foreground">{description}</p>
  {#if action}<div class="mt-2">{@render action()}</div>{/if}
</div>
