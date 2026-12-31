<script lang="ts">
  import { Field } from "@aksara/ui/field";
  import { ReasonDialog } from "@aksara/ui/reason-dialog";
  import { Input } from "@aksara/ui/ui/input";
  import type { Snippet } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import { closeTenantForm } from "#lib/features/tenants/schema.ts";
  import { isTenantGone } from "#lib/features/tenants/tenant-gone.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The page mounts this when the person asks: the form keeps the Lembaga of that moment (AB12).
  type Props = {
    data: SuperValidated<z.infer<typeof closeTenantForm>, FormMessage>;
    tenant: { id: string; name: string };
    onDone: () => void;
    onGone: () => void;
    onCancel: () => void;
  };
  let { data, tenant, onDone, onGone, onCancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  const opened = { ...tenant };

  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(
    { ...data, data: { tenant_id: opened.id, name: "", reason: "" } },
    {
      id: `close-tenant-${opened.id}`,
      validators: zod4Client(closeTenantForm),
      dataType: "json", // a reason keeps its line breaks
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onUpdated: ({ form: result }) => {
        if (isTenantGone(result.message?.code)) onGone();
        if (result.message?.type !== "success") return;
        toast.success(result.message.text);
        onDone();
      },
      onError: ({ result }) => {
        $message = { type: "error", text: result.error.message };
      },
    },
  );
</script>

{#snippet wrap(body: Snippet)}
  <form method="POST" action="?/close" {@attach fromAction(enhance)}>
    {@render body()}
  </form>
{/snippet}

{#snippet typedName()}
  <Field
    label="Ketik nama Lembaga"
    required
    hint={`Ketik “${opened.name}” untuk menutup.`}
    errors={$errors.name}
  >
    {#snippet children(control)}
      <Input {...control} name="name" autocomplete="off" bind:value={$form.name} />
    {/snippet}
  </Field>
{/snippet}

<ReasonDialog
  open
  title={`Tutup ${opened.name}?`}
  consequence="Anggota tidak bisa membuka Lembaga ini dan undangan yang masih terbuka berakhir. Pemilik bisa membukanya kembali selama 30 hari, lalu Lembaga dihapus."
  verb="Tutup Lembaga"
  variant="destructive"
  bind:reason={() => $form.reason, (next) => ($form.reason = next)}
  reasonError={$errors.reason?.[0]}
  min={5}
  note="Jangan tulis nama atau email."
  form={wrap}
  fields={typedName}
  message={$message?.type === "error" ? $message.text : undefined}
  submitting={$submitting}
  onClose={onCancel}
/>
