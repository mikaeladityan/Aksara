<script lang="ts">
  import { createSearcher } from "@aksara/ui/search-input";
  import { Button } from "@aksara/ui/ui/button";
  import { Input } from "@aksara/ui/ui/input";
  import MinusIcon from "@lucide/svelte/icons/minus";
  import PlusIcon from "@lucide/svelte/icons/plus";
  import SearchIcon from "@lucide/svelte/icons/search";
  import { onDestroy } from "svelte";
  import { stepZoom, ZOOM } from "#lib/features/organization/chart.ts";

  type Props = {
    text: string;
    zoom: number;
    allFolded: boolean;
    accounts: boolean;
    /** The text for the Account search, 300 ms after the last key; nothing below 3 letters. */
    onAccountSearch: (text: string | undefined) => void;
    onFoldAll: () => void;
  };
  let {
    text = $bindable(),
    zoom = $bindable(),
    allFolded,
    accounts,
    onAccountSearch,
    onFoldAll,
  }: Props = $props();

  const label = $derived(accounts ? "Cari divisi, jabatan, atau akun" : "Cari divisi atau jabatan");
  let sent: string | undefined;
  const searcher = createSearcher((next) => {
    sent = next;
    onAccountSearch(next);
  });
  onDestroy(searcher.cancel);

  function type(next: string) {
    text = next;
    if (!accounts) return;
    searcher.later(next);
    // A text that may not go to the API drops the answer of the one before it.
    if (sent !== undefined && next.trim().length < 3) {
      sent = undefined;
      onAccountSearch(undefined);
    }
  }
</script>

<div class="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
  <div class="relative md:w-72">
    <SearchIcon
      class="pointer-events-none absolute top-2.5 left-3 size-4 text-muted-foreground"
      aria-hidden="true"
    />
    <Input
      type="search"
      class="h-9 bg-card pl-9 text-xs md:text-xs"
      aria-label={label}
      placeholder={label}
      bind:value={() => text, (next) => type(next ?? "")}
    />
  </div>
  <div class="flex items-center gap-2">
    <Button variant="outline" size="sm" class="h-9" onclick={onFoldAll}>
      {allFolded ? "Buka semua" : "Lipat semua"}
    </Button>
    <Button
      variant="outline"
      size="icon"
      class="size-9"
      aria-label="Perkecil"
      disabled={zoom <= ZOOM.min}
      onclick={() => (zoom = stepZoom(zoom, -1))}
    >
      <MinusIcon aria-hidden="true" />
    </Button>
    <span class="w-10 text-center text-xs" role="status">{zoom}%</span>
    <Button
      variant="outline"
      size="icon"
      class="size-9"
      aria-label="Perbesar"
      disabled={zoom >= ZOOM.max}
      onclick={() => (zoom = stepZoom(zoom, 1))}
    >
      <PlusIcon aria-hidden="true" />
    </Button>
  </div>
</div>
