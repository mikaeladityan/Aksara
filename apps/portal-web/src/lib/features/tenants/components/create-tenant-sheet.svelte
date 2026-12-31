<script lang="ts">
  import { FormSheet } from "@aksara/ui/form-sheet";
  import Building2Icon from "@lucide/svelte/icons/building-2";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import DraftGuard from "#lib/components/draft-guard.svelte";
  import type { createTenantForm } from "#lib/features/tenants/schema.ts";
  import type { FormMessage } from "#lib/server/form.ts";
  import CreateTenantForm from "./create-tenant-form.svelte";

  type Props = {
    data: SuperValidated<z.infer<typeof createTenantForm>, FormMessage>;
    open: boolean;
    onClose: () => void;
    onCreated: () => void;
    onCheck: () => void;
  };
  let { data, open, onClose, onCreated, onCheck }: Props = $props();
  let form = $state<ReturnType<typeof CreateTenantForm>>();

  const isDirty = () => open && (form?.isDirty() ?? false);
</script>

<FormSheet
  {open}
  title="Buat Lembaga"
  help="Anda menjadi Pemiliknya."
  icon={Building2Icon}
  isDirty={() => form?.isDirty() ?? false}
  {onClose}
>
  {#snippet children(cancel)}
    <CreateTenantForm bind:this={form} {data} {onCreated} {onCheck} onCancel={cancel} />
  {/snippet}
</FormSheet>
<DraftGuard {isDirty} />
