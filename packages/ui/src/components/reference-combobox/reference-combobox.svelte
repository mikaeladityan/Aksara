<script lang="ts" module>
  export type Option = { id: string; label: string; hint?: string };
</script>

<script lang="ts">
  // One choice for every reference (rbac): the server searches, so the command never filters.
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import { onDestroy, onMount } from "svelte";
  import { Button } from "#ui/components/ui/button/index.ts";
  import * as Command from "#ui/components/ui/command/index.ts";
  import * as Popover from "#ui/components/ui/popover/index.ts";
  import type { FieldControl } from "#ui/components/field/index.ts";
  import { createSearcher, searchProblem } from "#ui/components/search-input/searchable.ts";
  import { cn } from "#ui/utils.ts";

  type Props = Partial<FieldControl> & {
    "aria-label"?: string;
    class?: string;
    disabled?: boolean;
    value?: string;
    selectedLabel?: string;
    search: (q: string | undefined) => Promise<Option[]>;
    placeholder: string;
    /** The hint inside the search box. */
    searchPlaceholder?: string;
    /** Adds a row that clears the value, for a filter. */
    emptyLabel?: string;
    /** The text of a search without a match. */
    emptyText?: string;
    /** The text of a failed load. */
    failedText?: string;
    name?: string;
    /** The search filters a loaded list: it runs on every letter, without the 3-letter rule. */
    local?: boolean;
    /** A row that makes a new record from the typed text. No label: no row. */
    create?: { label: (text: string) => string | undefined; run: (text: string) => void };
    /** Opens the list when the component mounts, for a button that asked for it. */
    autoOpen?: boolean;
  };
  let {
    value = $bindable(),
    selectedLabel,
    search,
    placeholder,
    searchPlaceholder,
    emptyLabel,
    emptyText = "Tidak ada yang cocok.",
    failedText = "Gagal memuat pilihan.",
    name,
    local = false,
    create,
    autoOpen = false,
    disabled,
    class: className,
    ...restProps
  }: Props = $props();
  const id = $props.id();

  let open = $state(false);
  let query = $state("");
  let options = $state.raw<Option[]>([]);
  let status = $state<"loading" | "ready" | "failed">("loading");
  let picked = $state.raw<Option>();
  let latest = 0;

  const problem = $derived(local ? undefined : searchProblem(query));
  const createLabel = $derived(query.trim() ? create?.label(query.trim()) : undefined);
  const label = $derived(
    value === undefined || value === ""
      ? (emptyLabel ?? placeholder)
      : picked?.id === value
        ? picked.label
        : (selectedLabel ?? placeholder),
  );

  async function load(q: string | undefined) {
    const request = ++latest;
    status = "loading";
    try {
      const answer = await search(q);
      if (request !== latest) return;
      options = answer;
      status = "ready";
    } catch {
      if (request === latest) status = "failed";
    }
  }
  const searcher = createSearcher(load);
  onDestroy(searcher.cancel);
  onMount(() => {
    if (autoOpen) setOpen(true);
  });

  function setOpen(next: boolean) {
    open = next;
    searcher.cancel();
    if (!next) return;
    query = "";
    void load(undefined);
  }
  function type(next: string) {
    query = next;
    if (local) void load(next.trim() || undefined);
    else searcher.later(next);
  }
  function pick(option: Option | undefined) {
    picked = option;
    value = option?.id;
    setOpen(false);
  }
</script>

{#if name}<input type="hidden" {name} value={value ?? ""} />{/if}

<Popover.Root bind:open={() => open, setOpen}>
  <Popover.Trigger>
    {#snippet child({ props })}
      <Button
        {...props}
        {...restProps}
        variant="outline"
        role="combobox"
        aria-expanded={open}
        {disabled}
        class={cn("w-full justify-between font-normal", className)}
      >
        <span class="truncate">{label}</span>
        <ChevronDownIcon class="text-muted-foreground" aria-hidden="true" />
      </Button>
    {/snippet}
  </Popover.Trigger>
  <Popover.Content align="start" class="w-(--bits-popover-anchor-width) min-w-64 p-0">
    <Command.Root shouldFilter={false} label="Cari">
      <Command.Input
        bind:value={() => query, type}
        aria-label="Cari"
        placeholder={searchPlaceholder}
        aria-controls="{id}-list"
        aria-describedby={problem ? `${id}-hint` : undefined}
      />
      {#if problem}
        <p id="{id}-hint" class="px-2 pt-1 text-xs text-muted-foreground">{problem}</p>
      {/if}
      <Command.List id="{id}-list">
        {#if createLabel && status === "ready"}
          <Command.Item
            value="__create"
            onSelect={() => {
              const text = query.trim();
              setOpen(false);
              create?.run(text);
            }}
          >
            {createLabel}
          </Command.Item>
        {/if}
        {#if status === "loading"}
          <p role="status" class="p-3 text-center text-sm text-muted-foreground">Memuat…</p>
        {:else if status === "failed"}
          <div role="alert" class="flex flex-col items-center gap-2 p-3 text-sm">
            <p class="text-destructive">{failedText}</p>
            <Button variant="outline" size="sm" onclick={() => load(query.trim() || undefined)}>
              Coba lagi
            </Button>
          </div>
        {:else}
          {#if emptyLabel && !query}
            <Command.Item value="__empty" onSelect={() => pick(undefined)}>
              {emptyLabel}
            </Command.Item>
          {/if}
          {#each options as option (option.id)}
            <Command.Item
              value={option.id}
              data-checked={option.id === value}
              onSelect={() => pick(option)}
            >
              <span class="flex flex-col">
                <span>{option.label}</span>
                {#if option.hint}
                  <span class="text-xs text-muted-foreground">{option.hint}</span>
                {/if}
              </span>
            </Command.Item>
          {:else}
            <p role="status" class="p-3 text-center text-sm text-muted-foreground">
              {emptyText}
            </p>
          {/each}
        {/if}
      </Command.List>
    </Command.Root>
  </Popover.Content>
</Popover.Root>
