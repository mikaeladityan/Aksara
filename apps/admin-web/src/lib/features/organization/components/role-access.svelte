<script lang="ts">
  import { Badge } from "@aksara/ui/ui/badge";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { createQuery } from "@tanstack/svelte-query";
  import { moduleAccess } from "#lib/features/organization/chart.ts";
  import { permissionRegistryOptions } from "#lib/features/organization/queries.ts";

  type Props = {
    system: boolean;
    permissions?: string[];
    failed: boolean;
    canWrite: boolean;
    onRetry: () => void;
    onEdit: (copy: boolean) => void;
  };
  let { system, permissions, failed, canWrite, onRetry, onEdit }: Props = $props();

  const registry = createQuery(() => permissionRegistryOptions());
  // One derived reads both, every time (L007): the template skips the second read while the first waits,
  // and a query that nothing has read never tells the template about its answer.
  const loaded = $derived.by(() => {
    const groups = registry.data?.groups;
    const held = permissions;
    return groups && held ? { count: held.length, access: moduleAccess(groups, held) } : undefined;
  });
  const broken = $derived([registry.isError, failed].includes(true));
</script>

{#if system}
  <p class="text-sm">Akses penuh. Jabatan sistem memegang semua izin.</p>
{:else if broken}
  <div role="alert" class="flex flex-wrap items-center justify-between gap-2 text-sm">
    <span class="text-destructive">Hak akses belum bisa dimuat.</span>
    <Button
      variant="outline"
      size="sm"
      onclick={() => {
        onRetry();
        void registry.refetch();
      }}
    >
      Coba lagi
    </Button>
  </div>
{:else if !loaded}
  <div role="status" aria-label="Memuat hak akses"><Skeleton class="h-16 w-full" /></div>
{:else}
  {#if loaded.count === 0}
    <p class="text-sm text-muted-foreground">
      Belum ada izin. Akun di jabatan ini belum bisa membuka modul apa pun.
    </p>
  {:else}
    <p class="text-sm">{loaded.count} izin aktif</p>
    <ul class="flex flex-wrap gap-2">
      {#each loaded.access as item (item.module)}
        <li><Badge variant="outline">{item.label} {item.count}/{item.total}</Badge></li>
      {/each}
    </ul>
  {/if}
  {#if canWrite}
    <div class="flex flex-wrap gap-2">
      <Button size="sm" onclick={() => onEdit(false)}>Atur hak akses</Button>
      <Button size="sm" variant="outline" onclick={() => onEdit(true)}>Salin dari Jabatan…</Button>
    </div>
  {/if}
{/if}
