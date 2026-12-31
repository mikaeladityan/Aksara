<script lang="ts">
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<svelte:head><title>Beranda · Aksara Portal</title></svelte:head>

<div class="flex w-full flex-col gap-2">
  <h1 class="text-2xl font-bold tracking-tight wrap-anywhere">Selamat datang, {data.actor.name}</h1>
  <p class="text-sm text-muted-foreground">Fitur Lembaga dan kegiatan segera hadir di sini.</p>
</div>
