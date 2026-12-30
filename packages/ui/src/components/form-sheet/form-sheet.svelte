<script lang="ts">
  import type { Component, Snippet } from "svelte";
  import DiscardDialog from "../discard-dialog/discard-dialog.svelte";
  import * as Sheet from "#ui/components/ui/sheet/index.ts";

  type Props = {
    open: boolean;
    title: string;
    help: string;
    icon: Component;
    /** Read at the close: true when a draft would be lost. */
    isDirty: () => boolean;
    onClose: () => void;
    /** After the sheet is gone. */
    onClosed?: () => void;
    /** Answers true when it handled the close itself: something on the sheet must not get lost. */
    intercept?: () => boolean;
    /** Shows above the form, for example the stale banner. */
    notice?: Snippet;
    /** `close` asks first when there is a draft. Give it to "Batal". */
    children: Snippet<[close: () => void]>;
  };
  let {
    open,
    title,
    help,
    icon: Icon,
    isDirty,
    onClose,
    onClosed,
    intercept,
    notice,
    children,
  }: Props = $props();

  let asking = $state(false);
  let opener: HTMLElement | null = null; // not state: nothing renders it

  // The sheet has no trigger of its own: remember who had the focus, and give it back.
  function remember() {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  }
  function giveBack(event: Event) {
    event.preventDefault();
    opener?.focus();
  }

  function setOpen(next: boolean) {
    if (next || intercept?.()) return;
    if (isDirty()) asking = true;
    else onClose();
  }
</script>

<Sheet.Root bind:open={() => open, setOpen}>
  <Sheet.Content
    class="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-md"
    onOpenAutoFocus={remember}
    onCloseAutoFocus={(event) => {
      giveBack(event);
      onClosed?.();
    }}
  >
    <Sheet.Header class="flex-row items-start gap-3 pr-14">
      <span class="rounded-md bg-primary/10 p-2.5 text-primary">
        <Icon class="size-5" aria-hidden="true" />
      </span>
      <div class="flex flex-col gap-0.5">
        <Sheet.Title class="text-base font-bold text-foreground">{title}</Sheet.Title>
        <Sheet.Description>{help}</Sheet.Description>
      </div>
    </Sheet.Header>
    {#if notice}<div class="px-4 pb-4">{@render notice()}</div>{/if}
    {@render children(() => setOpen(false))}
  </Sheet.Content>
</Sheet.Root>

<DiscardDialog
  open={asking}
  onDiscard={() => {
    asking = false;
    onClose();
  }}
  onCancel={() => (asking = false)}
  onCloseAutoFocus={(event) => {
    if (!open) giveBack(event);
  }}
/>
