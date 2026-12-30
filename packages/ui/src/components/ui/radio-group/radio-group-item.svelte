<script lang="ts">
  // A segment of a row of choices: the text is the control. It keeps the radio semantics of Bits UI.
  import { RadioGroup as RadioGroupPrimitive } from "bits-ui";
  import { cn } from "#ui/utils.ts";

  let {
    ref = $bindable(null),
    class: className,
    ...restProps
  }: RadioGroupPrimitive.ItemProps = $props();
</script>

<RadioGroupPrimitive.Item
  bind:ref
  data-slot="radio-group-item"
  class={cn(
    "inline-flex min-h-7 items-center justify-center rounded-sm px-3 text-xs font-bold whitespace-nowrap text-muted-foreground outline-hidden transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring data-checked:bg-primary data-checked:text-primary-foreground disabled:cursor-not-allowed disabled:opacity-50",
    className,
  )}
  {...restProps}
/>
