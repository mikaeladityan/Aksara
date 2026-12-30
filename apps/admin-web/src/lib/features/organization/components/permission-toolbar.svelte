<script lang="ts">
  import { Input } from "@aksara/ui/ui/input";
  import type { Snippet } from "svelte";

  type Props = {
    search: string;
    chosenCount: number;
    total: number;
    notice: string;
    copy: Snippet;
  };
  let { search = $bindable(), chosenCount, total, notice, copy }: Props = $props();
</script>

<div class="flex flex-wrap items-center gap-2">
  <Input
    type="search"
    class="min-w-48 flex-1"
    aria-label="Cari modul atau izin"
    placeholder="Cari modul atau izin…"
    bind:value={search}
  />
  <span class="rounded-md bg-muted px-3 py-2 text-xs text-muted-foreground">
    <strong class="text-foreground">{chosenCount}</strong> / {total} izin dipilih
  </span>
  {@render copy()}
</div>
<p role="status" class="text-xs text-muted-foreground empty:hidden">{notice}</p>
