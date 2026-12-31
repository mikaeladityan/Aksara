<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { Button } from "@aksara/ui/ui/button";
  import { createQuery } from "@tanstack/svelte-query";
  import { switchTenant } from "#lib/components/shell/switch-tenant.ts";
  import CreateTenantSheet from "#lib/features/tenants/components/create-tenant-sheet.svelte";
  import OwnInvitations from "#lib/features/tenants/components/own-invitations.svelte";
  import OwnTenants from "#lib/features/tenants/components/own-tenants.svelte";
  import {
    invitationListOptions,
    ownTenantsOptions,
    tenantKeys,
  } from "#lib/features/tenants/queries.ts";
  import { TENANT_HOME } from "#lib/navigation.ts";
  import { useRefresh, useTenantChange } from "#lib/query/tabs.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const refresh = useRefresh();
  const changeTenant = useTenantChange();
  // A tenant change clears the cache and loads this page again: `data` then picks up the new queries.
  const own = createQuery(() => (void data, ownTenantsOptions()));
  const invitations = createQuery(() => (void data, invitationListOptions()));

  let creating = $state(false);
  let notice = $state<string>();

  async function open(id: string) {
    notice = undefined;
    notice = (await switchTenant(id, changeTenant)) ?? undefined;
  }
</script>

<svelte:head><title>Beranda · Aksara Portal</title></svelte:head>

<div class="flex w-full flex-col gap-5">
  <div class="flex flex-wrap items-center justify-between gap-3">
    <h1 class="text-2xl font-bold tracking-tight wrap-anywhere">
      Selamat datang, {data.actor.name}
    </h1>
    <Button onclick={() => (creating = true)}>Buat Lembaga</Button>
  </div>
  <FormAlert message={notice} />

  <OwnInvitations
    rows={invitations.data?.items}
    failed={invitations.isError}
    onRetry={() => void invitations.refetch()}
  />
  <OwnTenants
    rows={own.data?.items}
    failed={own.isError}
    onRetry={() => void own.refetch()}
    onOpen={open}
    onCreate={() => (creating = true)}
    onReopened={() => void changeTenant("/")}
    onGone={() => refresh(tenantKeys.mine())}
  />
</div>

<CreateTenantSheet
  data={data.createForm}
  open={creating}
  onClose={() => (creating = false)}
  onCreated={() => {
    creating = false;
    void changeTenant(TENANT_HOME);
  }}
  onCheck={() => {
    creating = false;
    refresh(tenantKeys.mine());
  }}
/>
