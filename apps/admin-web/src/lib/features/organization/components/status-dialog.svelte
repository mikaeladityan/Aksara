<script lang="ts">
  // "Sembunyikan" and "Tampilkan lagi": one reason dialog. Its parent mounts it for one opening.
  import { ReasonDialog } from "@aksara/ui/reason-dialog";
  import { fromAction } from "svelte/attachments";
  import type { SuperValidated } from "sveltekit-superforms";
  import type { z } from "zod";
  import { actionForm } from "#lib/features/organization/action-form.ts";
  import { reasonForm } from "#lib/features/organization/schema.ts";
  import { recordMoved } from "#lib/record-moved.ts";
  import type { FormMessage } from "#lib/server/form.ts";

  type Props = {
    kind: "hide" | "show";
    data: SuperValidated<z.infer<typeof reasonForm>, FormMessage>;
    division: { id: string; name: string };
    onClose: () => void;
    onDone?: () => void;
  };
  let { kind, data, division, onClose, onDone }: Props = $props();

  // svelte-ignore state_referenced_locally
  const opened = { kind, id: division.id, name: division.name };
  const hide = opened.kind === "hide";
  // svelte-ignore state_referenced_locally
  const {
    form: values,
    errors,
    enhance,
    submitting,
    message,
  } = actionForm(
    { ...data, data: { reason: "" } },
    {
      id: `${opened.kind}-division`,
      schema: reasonForm,
      onDone: () => (onDone ?? onClose)(),
    },
  );
  const blocked = $derived(recordMoved($message?.code));
</script>

<ReasonDialog
  open
  title={hide ? `Sembunyikan divisi ${opened.name}?` : `Tampilkan lagi divisi ${opened.name}?`}
  consequence={hide
    ? "Divisi keluar dari bagan dan tidak bisa menerima jabatan atau akun baru."
    : "Divisi muncul lagi di bagan."}
  verb={hide ? "Sembunyikan" : "Tampilkan lagi"}
  variant={hide ? "warning" : "default"}
  bind:reason={$values.reason}
  reasonError={$errors.reason?.[0]}
  message={$message?.type === "error" ? $message.text : undefined}
  submitting={$submitting}
  {blocked}
  onReload={blocked ? onClose : undefined}
  {onClose}
>
  {#snippet form(body)}
    <form
      method="POST"
      action="?/{opened.kind}Division&id={opened.id}"
      {@attach fromAction(enhance)}
    >
      {@render body()}
    </form>
  {/snippet}
</ReasonDialog>
