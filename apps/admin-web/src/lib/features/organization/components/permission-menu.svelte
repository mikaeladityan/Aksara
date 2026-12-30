<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import { moduleText } from "#lib/features/organization/permission-draft.ts";
  import { cn } from "@aksara/ui/utils";

  type Group = { module: string; keys: readonly string[] };
  type Props = {
    groups: readonly Group[];
    draft: readonly string[];
    /** Nothing: all modules. */
    chosen: string | undefined;
    onChoose: (module: string | undefined) => void;
  };
  let { groups, draft, chosen, onChoose }: Props = $props();

  const count = (keys: readonly string[]) =>
    `${keys.filter((key) => draft.includes(key)).length} / ${keys.length}`;
  const headings = $derived([...new Set(groups.map((group) => moduleText(group.module).group))]);
  const all = $derived(groups.flatMap((group) => group.keys));
</script>

{#snippet entry(label: string, total: string, module: string | undefined)}
  <Button
    variant="ghost"
    class={cn(
      "h-9 shrink-0 justify-between gap-3 px-3 md:w-full",
      chosen === module && "bg-primary text-primary-foreground hover:bg-primary/90",
    )}
    aria-current={chosen === module ? "true" : undefined}
    onclick={() => onChoose(module)}
  >
    <span class="truncate">{label}</span>
    <span class="font-mono text-xs tabular-nums">{total}</span>
  </Button>
{/snippet}

<nav
  aria-label="Modul"
  class="flex shrink-0 gap-1 overflow-x-auto rounded-md border border-border bg-muted/50 p-2 md:min-h-0 md:flex-1 md:flex-col md:overflow-x-hidden md:overflow-y-auto"
>
  {@render entry("Semua modul", count(all), undefined)}
  {#each headings as heading (heading)}
    <p class="hidden px-3 pt-3 text-[10px] font-black text-muted-foreground uppercase md:block">
      {heading}
    </p>
    {#each groups.filter((group) => moduleText(group.module).group === heading) as group (group.module)}
      {@render entry(moduleText(group.module).label, count(group.keys), group.module)}
    {/each}
  {/each}
</nav>
