<script lang="ts">
  import { cn, type WithElementRef } from "#ui/utils.ts";
  import type { HTMLAttributes, HTMLTableAttributes } from "svelte/elements";

  let {
    ref = $bindable(null),
    class: className,
    containerProps,
    children,
    ...restProps
  }: WithElementRef<HTMLTableAttributes> & {
    /** The box that scrolls a wide table: give it a name and a tab stop, so a keyboard can scroll it. */
    containerProps?: HTMLAttributes<HTMLDivElement>;
  } = $props();
</script>

<div
  data-slot="table-container"
  {...containerProps}
  class="relative w-full overflow-x-auto rounded-md outline-hidden focus-visible:ring-2 focus-visible:ring-ring"
>
  <table
    bind:this={ref}
    data-slot="table"
    class={cn("w-full caption-bottom text-sm", className)}
    {...restProps}
  >
    {@render children?.()}
  </table>
</div>
