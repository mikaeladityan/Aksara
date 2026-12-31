<script lang="ts">
  import { BffError } from "@aksara/web-core/bff";
  import { createQuery } from "@tanstack/svelte-query";
  import { invalidate } from "$app/navigation";
  import TenantCloseDialog from "#lib/features/tenants/components/tenant-close-dialog.svelte";
  import TenantEditSheet from "#lib/features/tenants/components/tenant-edit-sheet.svelte";
  import TenantLeaveDialog from "#lib/features/tenants/components/tenant-leave-dialog.svelte";
  import TenantProfileView from "#lib/features/tenants/components/tenant-profile-view.svelte";
  import { TENANT_NAMES, tenantKeys, tenantProfileOptions } from "#lib/features/tenants/queries.ts";
  import { leaveIfGone } from "#lib/features/tenants/tenant-gone.ts";
  import { useRefresh, useTenantChange } from "#lib/query/tabs.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const refresh = useRefresh();
  const changeTenant = useTenantChange();
  // A switch loads this page again: `data` then holds the new Lembaga.
  const query = createQuery(() => tenantProfileOptions(data.tenantId));
  const profile = $derived(query.data);
  // The keys of the active Lembaga say nothing about another one.
  const permissions = $derived(
    data.active && data.active.id === profile?.id ? data.active.permissions : [],
  );

  let editing = $state(false);
  let closing = $state(false);
  let leaving = $state(false);

  function closeAll() {
    editing = false;
    closing = false;
    leaving = false;
  }

  function gone() {
    closeAll();
    leaveIfGone("not_a_member", changeTenant);
  }

  // A read can also find out that the Lembaga is gone. The navigation is the one side effect.
  $effect(() => {
    const code = query.error instanceof BffError ? query.error.code : undefined;
    if (leaveIfGone(code, changeTenant)) closeAll();
  });

  async function left() {
    closeAll();
    await changeTenant("/");
  }

  async function saved() {
    editing = false;
    refresh(tenantKeys.all);
    await invalidate(TENANT_NAMES); // the switcher shows the name
  }
</script>

<svelte:head><title>Profil Lembaga · Aksara Portal</title></svelte:head>

<TenantProfileView
  {profile}
  failed={query.isError}
  {permissions}
  onRetry={() => void query.refetch()}
  onEdit={() => (editing = true)}
  onCloseTenant={() => (closing = true)}
  onLeave={() => (leaving = true)}
/>

{#if profile}
  <TenantEditSheet
    data={data.editForm}
    open={editing}
    {profile}
    onFetch={async () => (await query.refetch()).data}
    onSaved={saved}
    onStale={() => refresh(tenantKeys.profile(profile.id))}
    onGone={gone}
    onClose={() => (editing = false)}
  />
  {#if closing}
    <TenantCloseDialog
      data={data.closeForm}
      tenant={profile}
      onDone={left}
      onGone={gone}
      onCancel={() => (closing = false)}
    />
  {/if}
  {#if leaving}
    <TenantLeaveDialog
      tenant={profile}
      onDone={left}
      onGone={gone}
      onCancel={() => (leaving = false)}
    />
  {/if}
{/if}
