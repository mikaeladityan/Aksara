<script lang="ts">
  import { can } from "@aksara/api-client";
  import { Pager } from "@aksara/ui/pager";
  import { Alert, AlertDescription } from "@aksara/ui/ui/alert";
  import { Button } from "@aksara/ui/ui/button";
  import * as Select from "@aksara/ui/ui/select";
  import * as Tabs from "@aksara/ui/ui/tabs";
  import { BffError } from "@aksara/web-core/bff";
  import UserPlusIcon from "@lucide/svelte/icons/user-plus";
  import { createQuery, keepPreviousData } from "@tanstack/svelte-query";
  import type { Attachment } from "svelte/attachments";
  import { goto, invalidate } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import InvitationWithdrawDialog from "#lib/features/tenants/components/invitation-withdraw-dialog.svelte";
  import LoadFailed from "#lib/features/tenants/components/load-failed.svelte";
  import MemberInviteSheet from "#lib/features/tenants/components/member-invite-sheet.svelte";
  import MemberRemoveDialog from "#lib/features/tenants/components/member-remove-dialog.svelte";
  import MemberRolesSheet from "#lib/features/tenants/components/member-roles-sheet.svelte";
  import MemberTable from "#lib/features/tenants/components/member-table.svelte";
  import SentInvitationTable from "#lib/features/tenants/components/sent-invitation-table.svelte";
  import { ROLE_LABELS } from "#lib/features/tenants/labels.ts";
  import { membersQuery } from "#lib/features/tenants/list-url.ts";
  import { rolesSaved } from "#lib/features/tenants/roles-saved.ts";
  import type { MemberRow, SentInvitation } from "#lib/features/tenants/members.server.ts";
  import {
    memberListOptions,
    sentInvitationOptions,
    TENANT_NAMES,
    tenantKeys,
  } from "#lib/features/tenants/queries.ts";
  import { memberSearch, ROLES, type MemberSearch } from "#lib/features/tenants/schema.ts";
  import { leaveIfGone } from "#lib/features/tenants/tenant-gone.ts";
  import { useRefresh, useTabsReload, useTenantChange } from "#lib/query/tabs.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const refresh = useRefresh();
  const changeTenant = useTenantChange();
  const reloadOtherTabs = useTabsReload();

  const search = $derived(data.search);
  const onMembers = $derived(search.tab === "members");
  const members = createQuery(() => ({
    ...memberListOptions(data.tenantId, search),
    enabled: onMembers,
    placeholderData: keepPreviousData,
  }));
  const sent = createQuery(() => ({
    ...sentInvitationOptions(data.tenantId, search),
    enabled: !onMembers,
    placeholderData: keepPreviousData,
  }));
  const query = $derived(onMembers ? members : sent);

  // The keys of the active Lembaga say nothing about another one.
  const permissions = $derived(data.active?.id === data.tenantId ? data.active.permissions : []);
  const canWrite = $derived(
    can({ permissions, references: [] }, "POST /portal/tenant/invitations"),
  );

  // Nothing renders a key, so a plain map is enough (FS09).
  const resendKeys = new Map<string, string>();

  let inviting = $state(false);
  // The row stays while its sheet closes.
  let edited = $state.raw<MemberRow>();
  let editing = $state(false);
  let removing = $state.raw<MemberRow>();
  let withdrawing = $state.raw<SentInvitation>();
  /** A button action of a row has no dialog: its error shows above the table (DS-M01). */
  // An object, so the same text a second time is a new error.
  let failure = $state.raw<{ text: string }>();

  /** A low row is far below the alert: without this, nothing seems to happen. */
  const reveal: Attachment<HTMLElement> = (node) => {
    const still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    node.scrollIntoView({ block: "center", behavior: still ? "auto" : "smooth" });
    node.focus({ preventScroll: true });
  };

  function closeAll() {
    inviting = false;
    editing = false;
    removing = undefined;
    withdrawing = undefined;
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

  function go(patch: Partial<MemberSearch>, kind: "tab" | "filter" | "page") {
    failure = undefined;
    const next = membersQuery({ ...search, cursor: undefined, ...patch });
    // reason of the cast: the path is a route of this app.
    void goto(resolve(`lembaga/members${next ? `?${next}` : ""}` as ""), {
      replace: kind === "filter",
      reset: false,
      state: kind === "page" && patch.cursor ? { back: true } : {},
    });
  }

  const openTab = (tab: string) => {
    go({ tab: memberSearch.shape.tab.parse(tab), role: undefined }, "tab");
  };

  const refreshMembers = () =>
    refresh(tenantKeys.members(data.tenantId), tenantKeys.sent(data.tenantId));
  const refreshSent = () => refresh(tenantKeys.sent(data.tenantId));

  async function saved() {
    const own = edited?.own === true;
    editing = false;
    // The own roles decide what this page, the sidebar, and the other tabs show.
    await rolesSaved(own, {
      reloadOtherTabs,
      readAgain: () => invalidate(TENANT_NAMES),
      refreshLists: refreshMembers,
    });
  }

  const rows = $derived(members.data?.items);
  const items = $derived(query.data?.items);
  const nextCursor = $derived(query.isPlaceholderData ? null : query.data?.next_cursor);
  const back = $derived(page.state.back === true);
</script>

<svelte:head><title>Anggota · Aksara Portal</title></svelte:head>

<div class="flex w-full flex-col gap-5">
  <div class="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
    <div>
      <h1 class="text-2xl font-bold tracking-tight">Anggota</h1>
      <p class="text-sm text-muted-foreground">Orang yang bekerja di Lembaga ini.</p>
    </div>
    {#if canWrite}
      <Button onclick={() => (inviting = true)}>
        <UserPlusIcon aria-hidden="true" />
        Undang anggota
      </Button>
    {/if}
  </div>

  <Tabs.Root bind:value={() => search.tab, openTab} class="gap-5">
    <Tabs.List>
      <Tabs.Trigger value="members">Anggota</Tabs.Trigger>
      <Tabs.Trigger value="invitations">Undangan</Tabs.Trigger>
    </Tabs.List>

    {#key failure}
      {#if failure}
        <Alert variant="destructive" role="alert" tabindex={-1} class="bg-card" {@attach reveal}>
          <AlertDescription>{failure.text}</AlertDescription>
        </Alert>
      {/if}
    {/key}

    <Tabs.Content value={search.tab} class="flex flex-col gap-5">
      {#if onMembers}
        <div
          class="flex flex-col gap-4 rounded-md border border-border bg-muted/50 p-4 md:flex-row md:items-center md:justify-between"
        >
          <Select.Root
            type="single"
            bind:value={
              () => search.role ?? "all",
              (value) => go({ role: memberSearch.shape.role.parse(value) }, "filter")
            }
          >
            <Select.Trigger
              aria-label="Peran"
              class="w-full bg-card text-xs data-[size=default]:h-9 md:w-48"
            >
              {search.role ? ROLE_LABELS[search.role] : "Semua peran"}
            </Select.Trigger>
            <Select.Content>
              <Select.Item value="all" label="Semua peran" />
              {#each ROLES as role (role)}
                <Select.Item value={role} label={ROLE_LABELS[role]} />
              {/each}
            </Select.Content>
          </Select.Root>
          {#if search.role}
            <Button
              variant="ghost"
              size="sm"
              class="h-9 self-start md:self-center"
              onclick={() => go({ role: undefined }, "filter")}
            >
              Hapus filter
            </Button>
          {/if}
        </div>
      {/if}

      {#if query.isError}
        <LoadFailed onRetry={() => void query.refetch()} />
      {:else}
        {#if onMembers}
          <MemberTable
            {rows}
            refreshing={members.isPlaceholderData}
            filtered={search.role !== undefined}
            alone={!search.role && !search.cursor && !nextCursor && rows?.length === 1}
            {canWrite}
            canHigh={data.high}
            onRoles={(row) => {
              edited = row;
              editing = true;
            }}
            onRemove={(row) => (removing = row)}
            onReset={() => go({ role: undefined }, "filter")}
          />
        {:else}
          <SentInvitationTable
            rows={sent.data?.items}
            refreshing={sent.isPlaceholderData}
            tenantId={data.tenantId}
            {canWrite}
            canHigh={data.high}
            keys={resendKeys}
            onInvite={() => (inviting = true)}
            onWithdraw={(row) => (withdrawing = row)}
            onResent={() => {
              failure = undefined;
              refreshSent();
            }}
            onFailed={(text, code) => {
              failure = { text };
              if (!leaveIfGone(code, changeTenant)) refreshSent();
            }}
          />
        {/if}
        {#if items}
          <Pager
            count="{items.length} {onMembers ? 'anggota' : 'undangan'} di halaman ini"
            onNext={nextCursor ? () => go({ cursor: nextCursor }, "page") : undefined}
            onPrevious={back ? () => history.back() : undefined}
            onFirst={!back && search.cursor ? () => go({}, "page") : undefined}
          />
        {/if}
      {/if}
    </Tabs.Content>
  </Tabs.Root>
</div>

{#if canWrite}
  <MemberInviteSheet
    data={data.inviteForm}
    open={inviting}
    tenantId={data.tenantId}
    canHigh={data.high}
    onInvited={() => {
      inviting = false;
      refreshSent();
    }}
    onGone={gone}
    onCheck={() => {
      inviting = false;
      refreshSent();
      go({ tab: "invitations", role: undefined }, "tab");
    }}
    onClose={() => (inviting = false)}
  />
  {#if edited}
    <MemberRolesSheet
      data={data.rolesForm}
      open={editing}
      tenantId={data.tenantId}
      member={edited}
      latest={rows?.find((row) => row.id === edited?.id)}
      canHigh={data.high}
      onFetch={async () =>
        (await members.refetch()).data?.items.find((row) => row.id === edited?.id)}
      onSaved={saved}
      onStale={refreshMembers}
      onGone={gone}
      onClose={() => (editing = false)}
    />
  {/if}
  {#if removing}
    <MemberRemoveDialog
      data={data.removeForm}
      tenantId={data.tenantId}
      member={removing}
      onDone={() => {
        removing = undefined;
        refreshMembers();
      }}
      onGone={gone}
      onCancel={() => (removing = undefined)}
    />
  {/if}
  {#if withdrawing}
    <InvitationWithdrawDialog
      tenantId={data.tenantId}
      invitation={withdrawing}
      onDone={() => {
        withdrawing = undefined;
        refreshSent();
      }}
      onGone={gone}
      onEnded={refreshSent}
      onCancel={() => (withdrawing = undefined)}
    />
  {/if}
{/if}
