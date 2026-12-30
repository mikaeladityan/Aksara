<script lang="ts">
  import CopyIcon from "@lucide/svelte/icons/copy";
  import { Button } from "#ui/components/ui/button/index.ts";
  import * as Dialog from "#ui/components/ui/dialog/index.ts";

  type Props = { open: boolean; title: string; help: string; value: string; onClose: () => void };
  let { open, title, help, value, onClose }: Props = $props();

  let note = $state("");

  // While the dialog closes, the props are empty already: show the last ones until it is gone.
  let last: { title: string; help: string; value: string } | undefined; // not state
  const shown = $derived.by(() => {
    if (open) last = { title, help, value };
    return last;
  });
  function forget() {
    if (last) last.value = ""; // the password leaves memory with the dialog
    last = undefined;
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(value);
      note = "Disalin.";
    } catch {
      note = "Tidak bisa menyalin otomatis. Pilih teksnya lalu salin sendiri.";
    }
  }
  function close() {
    note = "";
    onClose();
  }
</script>

<!-- DS-M02: shown once, so only its button closes it. -->
<Dialog.Root
  {open}
  onOpenChangeComplete={(next) => {
    if (!next) forget();
  }}
>
  <Dialog.Content
    showCloseButton={false}
    escapeKeydownBehavior="ignore"
    interactOutsideBehavior="ignore"
  >
    <Dialog.Header>
      <Dialog.Title>{shown?.title}</Dialog.Title>
      <Dialog.Description>{shown?.help}</Dialog.Description>
    </Dialog.Header>
    <p
      class="rounded-md border border-border bg-muted p-3 text-center font-mono break-all select-all"
    >
      {shown?.value}
    </p>
    <p role="status" class="text-xs text-muted-foreground">{note}</p>
    <Dialog.Footer>
      <Button variant="outline" onclick={copy}>
        <CopyIcon aria-hidden="true" />
        Salin
      </Button>
      <Button onclick={close}>Tutup</Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
