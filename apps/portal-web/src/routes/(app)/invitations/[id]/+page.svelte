<script lang="ts">
  import { createQuery } from "@tanstack/svelte-query";
  import { toast } from "svelte-sonner";
  import { browser } from "$app/env";
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import InvitationView from "#lib/features/tenants/components/invitation-view.svelte";
  import { invitationOptions, tenantKeys } from "#lib/features/tenants/queries.ts";
  import { TENANT_HOME } from "#lib/navigation.ts";
  import { useRefresh, useTenantChange } from "#lib/query/tabs.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const refresh = useRefresh();
  const changeTenant = useTenantChange();
  // No id: the page reads nothing and says that the invitation is not valid.
  const query = createQuery(() => ({
    ...invitationOptions(data.id ?? ""),
    enabled: browser && data.id !== null,
  }));
  const invitation = $derived(data.id === null ? null : query.data?.invitation);

  async function answered(done: "accept" | "decline") {
    const name = invitation?.tenant_name;
    if (done === "accept") {
      toast.success(`Anda menjadi anggota ${name}.`);
      await changeTenant(TENANT_HOME);
      return;
    }
    toast.success(`Undangan dari ${name} ditolak.`);
    await goto(resolve(""));
    refresh(tenantKeys.invitations());
  }
</script>

<svelte:head><title>Undangan · Aksara Portal</title></svelte:head>

<InvitationView
  {invitation}
  failed={query.isError}
  onRetry={() => void query.refetch()}
  onAnswered={answered}
  onStale={() => refresh(tenantKeys.invitation(data.id ?? ""))}
/>
