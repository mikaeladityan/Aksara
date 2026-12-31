<script lang="ts">
  import { createQuery } from "@tanstack/svelte-query";
  import { toast } from "svelte-sonner";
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
  const query = createQuery(() => invitationOptions(data.id));

  async function answered(done: "accept" | "decline") {
    const name = query.data?.invitation?.tenant_name;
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
  invitation={query.data ? query.data.invitation : undefined}
  failed={query.isError}
  onRetry={() => void query.refetch()}
  onAnswered={answered}
  onStale={() => refresh(tenantKeys.invitation(data.id))}
/>
