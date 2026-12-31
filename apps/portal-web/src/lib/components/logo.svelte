<script lang="ts">
  import { cn } from "@aksara/ui/utils";

  // The first path takes the text color, so a dark surface passes its own foreground.
  let { class: className }: { class?: string } = $props();
</script>

<svg
  viewBox="0 0 96 70"
  aria-hidden="true"
  class={cn("w-auto shrink-0 text-foreground", className)}
>
  <path class="fill-current" d="M37 0h22l37 70H72l-3-7V46L48 14 27 46v17l-3 7H0z" />
  <path
    class="fill-brand"
    d="M20 60l5-20c9 0 17 3 23 8 6-5 14-8 23-8l5 20c-11-2-21 0-28 6-7-6-17-8-28-6z"
  />
</svg>
