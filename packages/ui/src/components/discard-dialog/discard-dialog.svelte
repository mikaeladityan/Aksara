<script lang="ts">
  // DS-O05: asks before a draft is lost.
  import * as AlertDialog from "#ui/components/ui/alert-dialog/index.ts";

  type Props = {
    open: boolean;
    onDiscard: () => void;
    onCancel: () => void;
    onCloseAutoFocus?: (event: Event) => void;
  };
  let { open, onDiscard, onCancel, onCloseAutoFocus }: Props = $props();
</script>

<AlertDialog.Root bind:open={() => open, (next) => next || onCancel()}>
  <AlertDialog.Content {onCloseAutoFocus}>
    <AlertDialog.Header>
      <AlertDialog.Title>Buang perubahan?</AlertDialog.Title>
      <AlertDialog.Description>Isian yang belum disimpan akan hilang.</AlertDialog.Description>
    </AlertDialog.Header>
    <AlertDialog.Footer>
      <AlertDialog.Cancel>Batal</AlertDialog.Cancel>
      <AlertDialog.Action onclick={onDiscard}>Buang</AlertDialog.Action>
    </AlertDialog.Footer>
  </AlertDialog.Content>
</AlertDialog.Root>
