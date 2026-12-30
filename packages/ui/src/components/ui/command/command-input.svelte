<script lang="ts">
  import SearchIcon from "@lucide/svelte/icons/search";
  import { Command as CommandPrimitive } from "bits-ui";
  import { cn } from "#ui/utils.ts";

  let {
    ref = $bindable(null),
    class: className,
    value = $bindable(""),
    ...restProps
  }: CommandPrimitive.InputProps = $props();
</script>

<div
  data-slot="command-input-wrapper"
  class="flex h-9 items-center gap-2 rounded-md border border-input bg-card px-2 focus-within:border-ring focus-within:ring-2 focus-within:ring-ring"
>
  <SearchIcon class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
  <CommandPrimitive.Input
    bind:ref
    bind:value
    data-slot="command-input"
    class={cn(
      "w-full bg-transparent text-sm outline-hidden placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50",
      className,
    )}
    {...restProps}
  />
</div>
