<script lang="ts">
  import ChevronLeftIcon from "@lucide/svelte/icons/chevron-left";
  import type { Snippet } from "svelte";

  type Props = {
    backHref: string;
    backLabel: string;
    title: string;
    subtitle?: string;
    badge?: Snippet;
    actions?: Snippet;
  };
  let { backHref, backLabel, title, subtitle, badge, actions }: Props = $props();
</script>

<!-- The negative offsets cancel the p-4 md:p-6 of the shell, so it sticks flush (DS-F03). -->
<header
  class="sticky -top-4 z-10 -mx-4 -mt-4 flex flex-col gap-3 border-b border-border bg-background p-4 sm:flex-row sm:items-end sm:justify-between md:-top-6 md:-mx-6 md:-mt-6 md:px-6"
>
  <div class="flex min-w-0 flex-col gap-1 wrap-anywhere">
    <a
      href={backHref}
      class="flex w-fit items-center gap-1 rounded-sm text-xs font-bold text-muted-foreground hover:underline focus-visible:ring-2 focus-visible:ring-ring"
    >
      <ChevronLeftIcon class="size-3" aria-hidden="true" />
      {backLabel}
    </a>
    <div class="flex flex-wrap items-center gap-2">
      <h1 class="text-2xl font-bold tracking-tight">{title}</h1>
      <!-- A tinted badge passes the contrast check on a card only, not on the canvas. -->
      {#if badge}<span class="inline-flex rounded-full bg-card">{@render badge()}</span>{/if}
    </div>
    {#if subtitle}<p class="text-sm text-muted-foreground">{subtitle}</p>{/if}
  </div>
  {#if actions}<div class="flex flex-wrap gap-2 sm:justify-end">{@render actions()}</div>{/if}
</header>
