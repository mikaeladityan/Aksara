<script lang="ts">
  import { Button } from "@aksara/ui/ui/button";
  import { resolve } from "$app/paths";
  import { NOT_FOUND } from "@aksara/web-core/api-error";

  type Props = { status: number; message?: string; requestId?: string };
  let { status, message, requestId }: Props = $props();

  const TITLE: Record<number, string> = {
    403: "Anda tidak punya akses",
    404: NOT_FOUND,
  };
  const missing = $derived(status === 404);
  const title = $derived(TITLE[status] ?? "Terjadi kesalahan");
</script>

<svelte:head><title>{title} · Aksara Portal</title></svelte:head>
<main class="mx-auto flex max-w-md flex-col gap-3 p-6">
  <h1 class="text-2xl font-bold tracking-tight">{title}</h1>
  <p class="text-sm text-muted-foreground">
    {missing ? "Periksa alamatnya, atau kembali ke beranda." : message}
  </p>
  {#if !missing && requestId}
    <p class="text-xs text-muted-foreground">Kode bantuan: {requestId}</p>
  {/if}
  <div class="flex gap-2">
    {#if !missing}
      <Button onclick={() => location.reload()}>Coba lagi</Button>
    {/if}
    <Button variant={missing ? "default" : "outline"} href={resolve("")}>Ke beranda</Button>
  </div>
</main>
