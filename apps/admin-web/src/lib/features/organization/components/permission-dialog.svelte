<script lang="ts">
  import { DiscardDialog } from "@aksara/ui/discard-dialog";
  import * as Dialog from "@aksara/ui/ui/dialog";
  import { guardDraft } from "#lib/draft-guard.svelte.ts";
  import PermissionBody from "#lib/features/organization/components/permission-body.svelte";

  type Props = {
    roleId: string;
    actor: { role_id: string; permissions: readonly string[]; references: readonly string[] };
    open: boolean;
    /** Opens "Salin dari Jabatan…" at once. */
    copy: boolean;
    onClose: () => void;
  };
  let { roleId, actor, open, copy, onClose }: Props = $props();

  let body = $state<ReturnType<typeof PermissionBody>>();
  let asking = $state(false);
  const guard = guardDraft(() => open && (body?.isDirty() ?? false));
  let opener: HTMLElement | null = null; // not state: nothing renders it

  // The dialog has no trigger of its own: remember who had the focus, and give it back.
  function remember() {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  }

  function giveBack(event: Event) {
    event.preventDefault();
    opener?.focus();
  }

  function setOpen(next: boolean) {
    if (next) return;
    if (body?.isDirty()) asking = true;
    else onClose();
  }
</script>

<Dialog.Root bind:open={() => open, setOpen}>
  <Dialog.Content
    class="flex h-dvh max-h-dvh w-full max-w-full flex-col gap-0 rounded-none p-0 sm:max-w-full md:h-[86dvh] md:max-w-250 md:rounded-md"
    onOpenAutoFocus={remember}
    onCloseAutoFocus={giveBack}
  >
    <PermissionBody
      bind:this={body}
      {roleId}
      {actor}
      {copy}
      onCancel={() => setOpen(false)}
      onDone={onClose}
    />
  </Dialog.Content>
</Dialog.Root>

<DiscardDialog
  open={asking || guard.asking}
  onDiscard={() => {
    asking = false;
    onClose();
    guard.leave(); // only when a link or Back asked
  }}
  onCancel={() => {
    asking = false;
    guard.stay();
  }}
  onCloseAutoFocus={(event) => {
    if (!open) giveBack(event);
  }}
/>
