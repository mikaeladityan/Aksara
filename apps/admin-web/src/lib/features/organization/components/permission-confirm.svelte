<script lang="ts">
  import * as AlertDialog from "@aksara/ui/ui/alert-dialog";
  import { permissionText } from "#lib/features/organization/permission-draft.ts";

  type Question = { kind: "own" } | { kind: "dependents"; key: string; others: string[] };
  type Props = { question?: Question; onConfirm: () => void; onCancel: () => void };
  let { question, onConfirm, onCancel }: Props = $props();

  const names = (keys: string[]) => keys.map((key) => permissionText(key).name).join(", ");
</script>

<AlertDialog.Root open={question !== undefined} onOpenChange={(open) => !open && onCancel()}>
  <AlertDialog.Content>
    {#if question}
      <AlertDialog.Header>
        <AlertDialog.Title>
          {question.kind === "own"
            ? "Simpan hak akses?"
            : `Hapus izin ${permissionText(question.key).name}?`}
        </AlertDialog.Title>
        <AlertDialog.Description>
          {question.kind === "own"
            ? "Anda akan kehilangan akses untuk mengubah halaman ini."
            : `${names(question.others)} ikut dihapus karena memerlukan izin ini.`}
        </AlertDialog.Description>
      </AlertDialog.Header>
      <AlertDialog.Footer>
        <AlertDialog.Cancel>Batal</AlertDialog.Cancel>
        <AlertDialog.Action onclick={onConfirm}>
          {question.kind === "own" ? "Simpan hak akses" : "Hapus"}
        </AlertDialog.Action>
      </AlertDialog.Footer>
    {/if}
  </AlertDialog.Content>
</AlertDialog.Root>
