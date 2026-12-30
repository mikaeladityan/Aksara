<script lang="ts">
  // An action that OR3 or OR4 refuses is off, with its reason below.
  import { Button } from "@aksara/ui/ui/button";
  import type { Snippet } from "svelte";

  type Props = {
    refusal?: string;
    variant?: "outline" | "destructive";
    onclick: () => void;
    children: Snippet;
  };
  let { refusal, variant = "outline", onclick, children }: Props = $props();
  const id = $props.id();
</script>

<div class="flex flex-col items-start gap-1">
  <Button
    {variant}
    size="sm"
    disabled={refusal !== undefined}
    aria-describedby={refusal ? `${id}-refusal` : undefined}
    {onclick}
  >
    {@render children()}
  </Button>
  {#if refusal}<p id="{id}-refusal" class="text-xs text-muted-foreground">{refusal}</p>{/if}
</div>
