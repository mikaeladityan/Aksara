<script lang="ts">
  import { FormAlert } from "@aksara/ui/form-alert";
  import { SubmitButton } from "@aksara/ui/submit-button";
  import * as AlertDialog from "@aksara/ui/ui/alert-dialog";
  import { fromAction } from "svelte/attachments";
  import { toast } from "svelte-sonner";
  import { defaults, superForm } from "sveltekit-superforms";
  import { zod4, zod4Client } from "sveltekit-superforms/adapters";
  import { deletePositionForm } from "#lib/features/organization/schema.ts";
  import { structureKeys } from "#lib/query/structure.ts";
  import { useRefresh } from "#lib/query/tabs.ts";
  import type { PositionRow } from "#lib/features/organization/organization.server.ts";

  // Mounted for one Position and one opening.
  type Props = { position: PositionRow; onClose: () => void };
  let { position, onClose }: Props = $props();
  const refresh = useRefresh();

  // svelte-ignore state_referenced_locally
  const { id, name } = position;

  const { form, enhance, submitting, message } = superForm(
    { ...defaults(zod4(deletePositionForm), { id: "delete-position" }), data: { id } },
    {
      id: "delete-position",
      validators: zod4Client(deletePositionForm),
      resetForm: false,
      invalidateAll: false,
      applyAction: false,
      onUpdated: ({ form: result }) => {
        if (result.message?.type === "success") {
          toast.success(result.message.text);
          refresh(...structureKeys);
          onClose();
        } else if (result.message) refresh(...structureKeys);
      },
      onError: ({ result }) => {
        $message = { type: "error", text: result.error.message };
        refresh(...structureKeys);
      },
    },
  );
</script>

<AlertDialog.Root open onOpenChange={(open) => !open && onClose()}>
  <AlertDialog.Content>
    <AlertDialog.Header>
      <AlertDialog.Title>Hapus posisi {name}?</AlertDialog.Title>
      <AlertDialog.Description>
        Posisi yang dihapus tidak bisa dipakai lagi.
      </AlertDialog.Description>
    </AlertDialog.Header>
    <form method="POST" action="?/deletePosition" {@attach fromAction(enhance)}>
      <input type="hidden" name="id" value={$form.id} />
      <FormAlert message={$message?.type === "error" ? $message.text : undefined} />
      <AlertDialog.Footer>
        <AlertDialog.Cancel type="button">Batal</AlertDialog.Cancel>
        <SubmitButton variant="destructive" submitting={$submitting}>Hapus</SubmitButton>
      </AlertDialog.Footer>
    </form>
  </AlertDialog.Content>
</AlertDialog.Root>
