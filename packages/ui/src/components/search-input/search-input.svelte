<script lang="ts">
  import SearchIcon from "@lucide/svelte/icons/search";
  import XIcon from "@lucide/svelte/icons/x";
  import { onDestroy } from "svelte";
  import { Button } from "#ui/components/ui/button/index.ts";
  import { Input } from "#ui/components/ui/input/index.ts";
  import * as Tooltip from "#ui/components/ui/tooltip/index.ts";
  import { cn } from "#ui/utils.ts";
  import { createSearcher, searchProblem } from "./searchable.ts";

  type Props = {
    label: string;
    onSearch: (text: string | undefined) => void;
    value?: string;
    placeholder?: string;
    class?: string;
  };
  let {
    label,
    onSearch,
    value = $bindable(""),
    placeholder = label,
    class: className,
  }: Props = $props();
  const id = $props.id();

  const searcher = createSearcher((text) => onSearch(text));
  onDestroy(searcher.cancel);
  const problem = $derived(searchProblem(value));
  let input = $state<HTMLInputElement | null>(null);

  function clear() {
    value = "";
    searcher.now("");
    input?.focus();
  }
</script>

<div class={cn("flex flex-col gap-1", className)}>
  <div class="relative">
    <SearchIcon
      class="pointer-events-none absolute top-2.5 left-3 size-4 text-muted-foreground"
      aria-hidden="true"
    />
    <Input
      bind:ref={input}
      bind:value={
        () => value,
        (next) => {
          value = next ?? "";
          searcher.later(value);
        }
      }
      type="search"
      class="h-9 pr-9 pl-9 text-xs md:text-xs [&::-webkit-search-cancel-button]:appearance-none"
      aria-label={label}
      aria-describedby={problem ? `${id}-hint` : undefined}
      {placeholder}
      onkeydown={(event) => {
        if (event.key !== "Enter") return;
        event.preventDefault();
        searcher.now(value);
      }}
    />
    {#if value}
      <Tooltip.Provider>
        <Tooltip.Root>
          <Tooltip.Trigger>
            {#snippet child({ props })}
              <Button
                {...props}
                variant="ghost"
                size="icon"
                class="absolute top-0 right-0 size-9 text-muted-foreground"
                aria-label="Hapus pencarian"
                onclick={clear}
              >
                <XIcon aria-hidden="true" />
              </Button>
            {/snippet}
          </Tooltip.Trigger>
          <Tooltip.Content>Hapus pencarian</Tooltip.Content>
        </Tooltip.Root>
      </Tooltip.Provider>
    {/if}
  </div>
  {#if problem}<p id="{id}-hint" class="text-xs text-muted-foreground">{problem}</p>{/if}
</div>
