<script lang="ts">
  import { ReasonDialog } from "@aksara/ui/reason-dialog";
  import type { Snippet } from "svelte";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { superForm, type SuperValidated } from "sveltekit-superforms";
  import { zod4Client } from "sveltekit-superforms/adapters";
  import type { z } from "zod";
  import type { MemberRow } from "#lib/features/tenants/members.server.ts";
  import { removeMemberForm } from "#lib/features/tenants/schema.ts";
  import { isTenantGone } from "#lib/features/tenants/tenant-gone.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  // The page mounts this when the person asks: the form keeps the Lembaga of that moment (AB12).
  type Props = {
    data: SuperValidated<z.infer<typeof removeMemberForm>, FormMessage>;
    tenantId: string;
    member: MemberRow;
    onDone: () => void;
    onGone: () => void;
    onCancel: () => void;
  };
  let { data, tenantId, member, onDone, onGone, onCancel }: Props = $props();

  // svelte-ignore state_referenced_locally
  const opened = { tenant_id: tenantId, id: member.id, reason: "" };
  // svelte-ignore state_referenced_locally
  const name = member.name;

  // svelte-ignore state_referenced_locally
  const { form, errors, enhance, submitting, message } = superForm(
    { ...data, data: opened },
    {
      id: `remove-member-${opened.id}`,
      validators: zod4Client(removeMemberForm),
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
  <form method="POST" action="?/remove" {@attach fromAction(enhance)}>
    {@render body()}
  </form>
{/snippet}

<ReasonDialog
  open
  title={`Hapus ${name} dari Lembaga?`}
  consequence="Aksesnya berakhir sekarang. Undangan yang dikirim orang ini juga berakhir."
  verb="Hapus anggota"
  variant="destructive"
  bind:reason={() => $form.reason, (next) => ($form.reason = next)}
  reasonError={$errors.reason?.[0]}
  min={5}
  note="Jangan tulis nama atau email."
  form={wrap}
  message={$message?.type === "error" ? $message.text : undefined}
  submitting={$submitting}
  onClose={onCancel}
/>
