<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import Building2Icon from "@lucide/svelte/icons/building-2";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import type { editTenantForm } from "#lib/features/tenants/schema.ts";
  import type { TenantProfile } from "#lib/features/tenants/tenants.server.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import TenantEditForm from "./tenant-edit-form.svelte";

  type Props = {
    data: SuperValidated<z.infer<typeof editTenantForm>, FormMessage>;
    open: boolean;
    profile: TenantProfile;
    onFetch: () => Promise<TenantProfile | undefined>;
    onSaved: () => void;
    onStale: () => void;
    onGone: () => void;
    onClose: () => void;
  };
  let { data, open, profile, onFetch, onSaved, onStale, onGone, onClose }: Props = $props();
  let form = $state<ReturnType<typeof TenantEditForm>>();

  const isDirty = () => open && (form?.isDirty() ?? false);
</script>

<FormSheet
  {open}
  title="Ubah profil Lembaga"
  help="Nama, jenis, dan kota."
  icon={Building2Icon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
>
  {#snippet children(cancel)}
    <TenantEditForm
      bind:this={form}
      {data}
      {profile}
      {onFetch}
      {onSaved}
      {onStale}
      {onGone}
      onCancel={cancel}
    />
  {/snippet}
</FormSheet>
<DraftGuard {isDirty} />
