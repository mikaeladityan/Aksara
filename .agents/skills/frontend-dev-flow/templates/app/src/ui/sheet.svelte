<script lang="ts">
  // Stands for the Sheet of @aksara/ui: Bits UI gives focus trap, Escape, and the return of the focus.
  import { AlertDialog, Dialog } from "bits-ui";
  import type { Snippet } from "svelte";
  import Button from "./button.svelte";

  type Props = {
    open: boolean;
    title: string;
    dirty: boolean;
    onClose: () => void;
    /** `close` asks first when there is a draft. Give it to "Batal". */
    children: Snippet<[close: () => void]>;
  };
  let { open, title, dirty, onClose, children }: Props = $props();
  let asking = $state(false);
  let opener: HTMLElement | null = null; // not state: nothing renders it

  // The sheet has no Dialog.Trigger: a row button opens it. So remember who had the focus, and give it back.
  const remember = () => {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  };
  const giveBack = (event: Event) => {
    event.preventDefault();
    opener?.focus();
  };

  function setOpen(next: boolean) {
    if (next) return;
    if (dirty) asking = true;
    else onClose();
  }
</script>

<Dialog.Root bind:open={() => open, setOpen}>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 bg-overlay" />
    <Dialog.Content
      onOpenAutoFocus={remember}
      onCloseAutoFocus={giveBack}
      class="fixed inset-y-0 right-0 flex w-full max-w-md flex-col gap-4 border-l border-border bg-background p-4"
    >
      <Dialog.Title class="text-base font-bold">{title}</Dialog.Title>
      {@render children(() => setOpen(false))}
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>

<AlertDialog.Root bind:open={asking}>
  <AlertDialog.Portal>
    <AlertDialog.Overlay class="fixed inset-0 bg-overlay" />
    <AlertDialog.Content
      onCloseAutoFocus={(event) => {
        if (!open) giveBack(event);
      }}
      class="fixed top-1/2 left-1/2 flex w-80 max-w-full -translate-x-1/2 -translate-y-1/2 flex-col gap-4 rounded-md border border-border bg-card p-4"
    >
      <AlertDialog.Title class="text-base font-bold">Buang perubahan?</AlertDialog.Title>
      <AlertDialog.Description class="text-sm text-muted-foreground">
        Isian yang belum disimpan akan hilang.
      </AlertDialog.Description>
      <div class="flex justify-end gap-2">
        <AlertDialog.Cancel>
          {#snippet child({ props })}<Button variant="outline" {...props}>Batal</Button>{/snippet}
        </AlertDialog.Cancel>
        <AlertDialog.Action
          onclick={() => {
            asking = false;
            onClose();
          }}
        >
          {#snippet child({ props })}<Button {...props}>Buang</Button>{/snippet}
        </AlertDialog.Action>
      </div>
    </AlertDialog.Content>
  </AlertDialog.Portal>
</AlertDialog.Root>
