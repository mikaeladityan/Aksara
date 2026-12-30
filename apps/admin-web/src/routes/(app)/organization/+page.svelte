<script lang="ts">
  import { can } from "@aksara/api-client";
  import { StaleBanner } from "@aksara/ui/stale-banner";
  import { Button } from "@aksara/ui/ui/button";
  import * as Tabs from "@aksara/ui/ui/tabs";
  import PlusIcon from "@lucide/svelte/icons/plus";
  import { createQuery, useQueryClient } from "@tanstack/svelte-query";
  import { afterNavigate, goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import RoleAccounts from "#lib/features/accounts/components/role-accounts.svelte";
  import { accountListOptions } from "#lib/features/accounts/queries.ts";
  import { accountSearch } from "#lib/features/accounts/schema.ts";
  import { chartUrl, divisionSheetId } from "#lib/features/organization/chart.ts";
  import DivisionCreateSheet from "#lib/features/organization/components/division-create-sheet.svelte";
  import DivisionSheet from "#lib/features/organization/components/division-sheet.svelte";
  import HiddenDivisions from "#lib/features/organization/components/hidden-divisions.svelte";
  import OrganizationChart from "#lib/features/organization/components/organization-chart.svelte";
  import PositionsTab from "#lib/features/organization/components/positions-tab.svelte";
  import RoleSheet from "#lib/features/organization/components/role-sheet.svelte";
  import { jabatanName } from "#lib/features/organization/labels.ts";
  import { organizationOptions } from "#lib/features/organization/queries.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const client = useQueryClient();
  const search = $derived(data.search);
  const actor = $derived({ ...data.actor, all_permissions: data.superAdmin });

  const chart = createQuery(() => ({
    ...organizationOptions(),
    enabled: search.tab === "chart",
    refetchInterval: 60_000,
  }));
  const divisions = $derived(chart.data?.divisions);

  const openRole = $derived(search.role);
  const openDivision = $derived(search.role ? undefined : search.division);
  const division = $derived.by(() => {
    const id = openRole ?? openDivision;
    if (!id || !divisions) return undefined;
    const found = divisionSheetId(divisions, openRole ? "role" : "division", id);
    return divisions.find((row) => row.id === found);
  });
  const role = $derived(division?.roles.find((row) => row.id === openRole));
  const gone = $derived(divisions !== undefined && !!(openRole ?? openDivision) && !division);

  let chartView = $state<ReturnType<typeof OrganizationChart>>();
  let creatingTop = $state(false);
  let creatingPosition = $state(false);

  type Target = Parameters<typeof chartUrl>[0];

  function open(target: Target) {
    // A sheet that opens from a sheet takes its place, so that closing leads to the chart.
    const inSheet = !!(search.role ?? search.division);
    // reason of the casts below: each path is a route of this app.
    void goto(resolve(chartUrl(target) as ""), {
      replace: inSheet,
      reset: false,
      state: inSheet ? page.state : { sheet: true },
    });
  }

  let removed = false; // not state: nothing renders it
  function close(gone = false) {
    removed = gone;
    if (page.state.sheet) history.back();
    else void goto(resolve("organization" as ""), { replace: true, reset: false });
  }

  // A closed sheet gives the focus back to its button, or to the chart when the record is gone.
  afterNavigate((navigation) => {
    const before = navigation.from?.url.searchParams;
    const id = before?.get("role") ?? before?.get("division");
    const after = navigation.to?.url.searchParams;
    if (!id || after?.has("role") || after?.has("division")) return;
    const target = removed ? undefined : id;
    removed = false;
    setTimeout(() => chartView?.focusNode(target));
  });

  const canReadAccounts = $derived(can(actor, "GET /admin/accounts"));
  async function findAccounts(q: string) {
    const found = await client.query(accountListOptions({ ...accountSearch.parse({}), q }));
    return found.items.map((account) => account.role_id);
  }

  const canCreateDivision = $derived(can(actor, "POST /admin/divisions"));
  const canCreatePosition = $derived(can(actor, "POST /admin/positions"));
</script>

<svelte:head><title>Organisasi · Aksara Admin</title></svelte:head>

<div class="flex w-full min-w-0 flex-col gap-5">
  <div class="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
    <div>
      <h1 class="text-2xl font-bold tracking-tight">Organisasi</h1>
      <p class="text-sm text-muted-foreground">Susun Divisi, Posisi, dan Jabatan tim internal.</p>
    </div>
    {#if search.tab === "chart" && canCreateDivision}
      <Button onclick={() => (creatingTop = true)}>
        <PlusIcon aria-hidden="true" />
        Divisi puncak
      </Button>
    {:else if search.tab === "positions" && canCreatePosition}
      <Button onclick={() => (creatingPosition = true)}>
        <PlusIcon aria-hidden="true" />
        Posisi baru
      </Button>
    {/if}
  </div>

  <Tabs.Root
    class="gap-5"
    bind:value={
      () => search.tab, (tab) => void goto(resolve(chartUrl({ tab }) as ""), { reset: false })
    }
  >
    <Tabs.List>
      <Tabs.Trigger value="chart">Bagan</Tabs.Trigger>
      <Tabs.Trigger value="positions">Posisi</Tabs.Trigger>
    </Tabs.List>
    <Tabs.Content value="chart" class="flex flex-col gap-4">
      {#if !canCreateDivision}
        <p class="text-sm text-muted-foreground">
          Mode lihat. Anda bisa membuka divisi dan jabatan, tetapi tidak bisa mengubah struktur.
        </p>
      {/if}
      {#if gone}<StaleBanner gone onReload={() => void chart.refetch()} />{/if}
      <OrganizationChart
        bind:this={chartView}
        {divisions}
        failed={chart.isError}
        canWrite={canCreateDivision}
        findAccounts={canReadAccounts ? findAccounts : undefined}
        openId={openRole}
        onRetry={() => void chart.refetch()}
        onCreate={() => (creatingTop = true)}
        onDivision={(id) => open({ division: id })}
        onRole={(id) => open({ role: id })}
      />
      {#if divisions && canCreateDivision}
        <HiddenDivisions {divisions} reasonData={data.reasonForm} confirmData={data.confirmForm} />
      {/if}
    </Tabs.Content>
    <Tabs.Content value="positions">
      {#if search.tab === "positions"}
        <PositionsTab
          {actor}
          create={creatingPosition}
          onCreateClosed={() => (creatingPosition = false)}
        />
      {/if}
    </Tabs.Content>
  </Tabs.Root>
</div>

{#if division && openDivision}
  {#key division.id}
    <DivisionSheet
      {division}
      divisions={divisions ?? []}
      {actor}
      forms={data}
      onFetch={async () =>
        (await chart.refetch()).data?.divisions.find((row) => row.id === division.id)}
      onClose={close}
      onRole={(id) => open({ role: id })}
    />
  {/key}
{:else if division && role}
  {#snippet accounts()}
    <RoleAccounts
      roleId={role.id}
      roleName={jabatanName(division.name, role.position.name)}
      system={role.position.is_system}
      {actor}
      moveData={data.moveForm}
    />
  {/snippet}
  {#key role.id}
    <RoleSheet
      {division}
      {role}
      divisions={divisions ?? []}
      {actor}
      confirmData={data.confirmForm}
      accounts={canReadAccounts ? accounts : undefined}
      onClose={close}
    />
  {/key}
{/if}
{#if canCreateDivision}
  <DivisionCreateSheet
    data={data.createForm}
    open={creatingTop}
    onClose={() => (creatingTop = false)}
  />
{/if}
