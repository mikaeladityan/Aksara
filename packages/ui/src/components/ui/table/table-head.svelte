<script lang="ts">
  import { cn, type WithElementRef } from "#ui/utils.ts";
  import type { HTMLThAttributes } from "svelte/elements";

  let {
    ref = $bindable(null),
    class: className,
    children,
    ...restProps
  }: WithElementRef<HTMLThAttributes> = $props();
</script>

<th
  bind:this={ref}
  data-slot="table-head"
  class={cn(
    "h-10 px-2 first:pl-4 last:pr-4 text-left align-middle text-[10px] font-bold whitespace-nowrap text-muted-foreground uppercase [&:has([role=checkbox])]:pr-0",
    className,
  )}
  {...restProps}
>
  {@render children?.()}
</th>
