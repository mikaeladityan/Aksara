<script lang="ts">
  // Stands for the Button of @aksara/ui.
  import type { HTMLButtonAttributes } from "svelte/elements";

  type Props = HTMLButtonAttributes & { variant?: "default" | "outline" };
  let {
    variant = "default",
    type = "button",
    class: className,
    children,
    ...rest
  }: Props = $props();
</script>

<button
  {type}
  class={[
    "inline-flex min-h-9 items-center justify-center rounded-md px-3 text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:opacity-50",
    variant === "default"
      ? "bg-primary text-primary-foreground"
      : "border border-input bg-card text-foreground",
    className,
  ]}
  {...rest}
>
  {@render children?.()}
</button>
