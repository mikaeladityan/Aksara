<script lang="ts">
  import { ObjectHeader } from "@aksara/ui/object-header";
  import { StatusBadge } from "@aksara/ui/status-badge";
  import { Button } from "@aksara/ui/ui/button";
  import { Skeleton } from "@aksara/ui/ui/skeleton";
  import { can, type Operation } from "@aksara/api-client";
  import { formatDate } from "@aksara/web-core/format";
  import { resolve } from "$app/paths";
  import { KIND_LABELS, roleNames } from "#lib/features/tenants/labels.ts";
  import type { TenantProfile } from "#lib/features/tenants/tenants.server.ts";
  import LoadFailed from "./load-failed.svelte";

  type Props = {
    profile: TenantProfile | undefined;
    failed: boolean;
    /** The own keys in this Lembaga. A leave needs none. */
    permissions: readonly string[];
    onRetry: () => void;
    onEdit: () => void;
    onCloseTenant: () => void;
    onLeave: () => void;
  };
  let { profile, failed, permissions, onRetry, onEdit, onCloseTenant, onLeave }: Props = $props();

  const allowed = (operation: Operation) => can({ permissions, references: [] }, operation);
</script>

{#if profile}
  <div class="flex w-full flex-col gap-5">
    <ObjectHeader backHref={resolve("")} backLabel="Beranda" title={profile.name}>
      {#snippet badge()}
        <StatusBadge label="Belum diperiksa Tim Aksara" tone="warning" />
      {/snippet}
      {#snippet actions()}
        {#if allowed("PATCH /portal/tenant")}
          <Button variant="outline" onclick={onEdit}>Ubah</Button>
        {/if}
        {#if allowed("POST /portal/tenant/close")}
          <Button variant="destructive" onclick={onCloseTenant}>Tutup Lembaga</Button>
        {/if}
      {/snippet}
    </ObjectHeader>
    <dl
      class="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 rounded-md border border-border bg-card p-4 text-sm"
    >
      <dt class="text-muted-foreground">Jenis</dt>
      <dd>{KIND_LABELS[profile.kind]}</dd>
      <dt class="text-muted-foreground">Kota</dt>
      <dd>{profile.city}</dd>
      <dt class="text-muted-foreground">Dibuat</dt>
      <dd>{formatDate(profile.created_at)}</dd>
      <dt class="text-muted-foreground">Peran Anda</dt>
      <dd>{roleNames(profile.roles)}</dd>
    </dl>
    <div>
      <Button variant="outline" onclick={onLeave}>Keluar dari Lembaga</Button>
    </div>
  </div>
{:else}
  <div class="flex w-full flex-col gap-5">
    <h1 class="sr-only">Profil Lembaga</h1>
    {#if failed}
      <LoadFailed {onRetry} />
    {:else}
      <Skeleton class="h-40 w-full animate-in fade-in fill-mode-backwards delay-1000" />
    {/if}
  </div>
{/if}
