<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";

  const TITLE: Record<number, string> = {
    403: "Anda tidak punya akses",
    404: "Halaman tidak ditemukan",
  };
  const title = $derived(TITLE[page.status] ?? "Terjadi kesalahan");
</script>

<svelte:head><title>{title} · Aksara Portal</title></svelte:head>
<main class="mx-auto flex max-w-md flex-col gap-3 p-6">
  <h1 class="text-2xl font-bold tracking-tight">{title}</h1>
  <p class="text-sm text-muted-foreground">{page.error?.message}</p>
  {#if page.error?.requestId}
    <p class="text-xs text-muted-foreground">Kode bantuan: {page.error.requestId}</p>
  {/if}
  <div class="flex gap-2">
    <Button onclick={() => location.reload()}>Coba lagi</Button>
    <Button variant="outline" href={resolve("")}>Ke beranda</Button>
  </div>
</main>
