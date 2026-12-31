<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import { NOT_FOUND } from "@aksara/web-core/api-error";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";

  const TITLE: Record<number, string> = {
    403: "Anda tidak punya akses",
    404: NOT_FOUND,
  };
  const title = $derived(TITLE[page.status] ?? "Terjadi kesalahan");
  // A missing page: a reload or a help code cannot help. A 404 of the API keeps its own text.
  const missing = $derived(page.status === 404 && page.error?.message === NOT_FOUND);
  const message = $derived(
    missing ? "Periksa alamatnya, atau kembali ke beranda." : page.error?.message,
  );
</script>

<svelte:head><title>{title} · Aksara Admin</title></svelte:head>
<main class="mx-auto flex max-w-md flex-col gap-3 p-6">
  <h1 class="text-2xl font-bold tracking-tight">{title}</h1>
  <p class="text-sm text-muted-foreground">{message}</p>
  {#if !missing && page.error?.requestId}
    <p class="text-xs text-muted-foreground">Kode bantuan: {page.error.requestId}</p>
  {/if}
  <div class="flex gap-2">
    {#if !missing}
      <Button onclick={() => location.reload()}>Coba lagi</Button>
    {/if}
    <Button variant={missing ? "default" : "outline"} href={resolve("")}>Ke beranda</Button>
  </div>
</main>
