<script lang="ts">
  import AccountDetail from "#lib/features/accounts/components/account-detail.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<!-- FS11: the title names the area, not the person. -->
<svelte:head><title>Detail akun · Aksara Admin</title></svelte:head>

{#key data.id}
  <AccountDetail
    id={data.id}
    actor={data.actor}
    superAdmin={data.superAdmin}
    editForm={data.editForm}
    forms={{ move: data.moveForm, reason: data.reasonForm, reset: data.resetForm }}
  />
{/key}
