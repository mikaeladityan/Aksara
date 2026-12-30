<script lang="ts">
  import { page } from "$app/state";
  import Button from "#ui/button.svelte";

  const TITLE: Record<number, string> = {
    403: "Anda tidak punya akses",
    404: "Halaman tidak ditemukan",
  };
  const title = $derived(TITLE[page.status] ?? "Terjadi kesalahan");
</script>

<svelte:head><title>{title} · Aksara</title></svelte:head>
<main class="mx-auto flex max-w-md flex-col gap-3 p-8">
  <h1 class="text-2xl font-bold">{title}</h1>
  <p>{page.error?.message}</p>
  {#if page.error?.requestId}<p class="text-xs text-muted-foreground">
      Kode bantuan: {page.error.requestId}
    </p>{/if}
  <Button onclick={() => location.reload()}>Coba lagi</Button>
</main>
