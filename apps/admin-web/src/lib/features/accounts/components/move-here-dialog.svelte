<script lang="ts">
  // The reason dialog of "Pindahkan akun ke sini". Its parent mounts it for one picked account.
  import { ReasonDialog } from "@aksara/ui/reason-dialog";
  import { fromAction } from "svelte/attachments";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import type { AccountDetail } from "#lib/features/accounts/accounts.server.ts";
  import { moveIntoForm } from "#lib/features/accounts/schema.ts";
  import { actionForm } from "#lib/features/organization/action-form.ts";
  import { recordMoved } from "#lib/record-moved.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    data: SuperValidated<z.infer<typeof moveIntoForm>, FormMessage>;
    account: AccountDetail;
    roleId: string;
    roleName: string;
    onClose: () => void;
  };
  let { data, account, roleId, roleName, onClose }: Props = $props();

  // svelte-ignore state_referenced_locally
  const opened = { id: account.id, name: account.name, version: account.version };
  // svelte-ignore state_referenced_locally
  const {
    form: values,
    errors,
    enhance,
    submitting,
    message,
  } = actionForm(
    {
      ...data,
      data: { account_id: opened.id, role_id: roleId, reason: "", version: opened.version },
    },
    { id: "move-here", schema: moveIntoForm, onDone: () => onClose() },
  );
  const blocked = $derived(recordMoved($message?.code));
</script>

<ReasonDialog
  open
  title="Pindahkan akun {opened.name} ke {roleName}?"
  consequence="Izinnya berubah pada permintaan berikutnya."
  verb="Pindah Jabatan"
  bind:reason={$values.reason}
  reasonError={$errors.reason?.[0]}
  message={$message?.type === "error" ? $message.text : undefined}
  submitting={$submitting}
  {blocked}
  onReload={blocked ? onClose : undefined}
  {onClose}
>
  {#snippet form(body)}
    <form method="POST" action="?/moveHere" {@attach fromAction(enhance)}>
      {@render body()}
    </form>
  {/snippet}
</ReasonDialog>
